# -*- coding: utf-8 -*-
"""RENDER-SDBHOST4-EV 探针（render worldrender 线·R203 沿留①「cabe0 谱内十二件宿主 own-body＋
FUN_6f6e7fa0 消费拓扑」）：十二体 own-body＝FUN_6f6c7600 414B/115（kind-3 行全扫双值匹配列表登记
器·死码候选）＋FUN_6f6cb570 76B/39（id→行柄反查）＋FUN_6f6cd880 248B/94（id 集合→行柄收集器·
死码候选）＋FUN_6f6cfc00 92B/39（两列极值 max+1 计数器·死码候选）＋FUN_6f6cfc90 782B/215 拆段
（WEUStringList 行名→列号 finder·'[%s]%s' 快路＋全表行扫慢路·WE 旗门）＋FUN_6f6d18d0 233B/87
（行集重建器·'.I' tag Storm!403 释放旧集）＋FUN_6f6d69d0 真体 172B/49＋跳表数据区 40B（族号→容器
行柄 getter 分派带·真界勘正笔＝R201「212B」实为真体＋数据区）＋三基带行预载走查器姊妹 89B×3
（FUN_6f71d460 CCliffDB/FUN_6f73dfa0 CTerrainDB/FUN_6f742f20 CWaterDB）＋FUN_6f73d020 1739B/469
拆段（CTerrainTexture 变体表低/高半字节重映射写方）＋FUN_6f7521b0 58B/27（CDoodadDB 行遍历泵·
非标序言 57 形·死码候选）＝FUN_6f6e7fa0 消费拓扑全图（E8 恰 2 站·上游 cb7e0 三通道零＝全链静态
死带）＋cabe0 23 站谱既档复钉。

用法：
  python -I evidence/parsers/probe_render_sdbhost4_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost4_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost4_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝十二址两形全库检索：均为 R201 增补六十七沿留点名级＋既档域点名（e0340/e0281/
e0134/e0252/band2-nines/w44g 等 extent/站级），own-body 体级零在档＝空洞成立。零 REA job〔零桥
capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost4-ev.txt")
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
    """cc≥2 回扫候选＋线性可达含站核验（R201 D4c 同通道）；失败返回 (cand,None,False)。"""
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


def host_ok(station, hs, he):
    h = host_of(station)
    return h is not None and h[2] and h[0] == hs and h[1] == he


# ---------- S1 十二体 extent＋真界 ----------
emit("")
emit("[S1] 十二体 extent＋真界（零桥 PE 直读·机器读·d69d0 真体＋跳表数据区勘正）")
BODIES = {
    "c7600": (0x6F6C7600, 0x6F6C779E, 115),
    "cb570": (0x6F6CB570, 0x6F6CB5BC, 39),
    "cd880": (0x6F6CD880, 0x6F6CD978, 94),
    "cfc00": (0x6F6CFC00, 0x6F6CFC5C, 39),
    "cfc90": (0x6F6CFC90, 0x6F6CFF9E, 215),
    "d18d0": (0x6F6D18D0, 0x6F6D19B9, 87),
    "d69d0": (0x6F6D69D0, 0x6F6D6A7C, 49),
    "71d460": (0x6F71D460, 0x6F71D4B9, 41),
    "73d020": (0x6F73D020, 0x6F73D6EB, 469),
    "73dfa0": (0x6F73DFA0, 0x6F73DFF9, 41),
    "742f20": (0x6F742F20, 0x6F742F79, 41),
    "7521b0": (0x6F7521B0, 0x6F7521EA, 27),
}
for tag, (va, end, n_expect) in BODIES.items():
    seq = decode_win(va, end)
    last = seq[-1]
    tail_ok = last[0] + len(bytes.fromhex(last[1])) == end and (
        last[2].startswith("ret")
        or (tag == "c7600" and last[2] == "jmp" and int(last[3], 16) == 0x6F6C7739))
    nxt = rb(end, 4)
    if tag == "d69d0":
        # 真体后邻＝跳表数据区（10×4B dword·非 cc 非序言）＝「extent 尾 ret 后随跳转表数据」族
        tbl = list(struct.unpack("<10I", rb(0x6F6D6A7C, 40)))
        tbl_want = [0x6F6D69E6, 0x6F6D69E6, 0x6F6D69E6, 0x6F6D69F8, 0x6F6D6A0A,
                    0x6F6D6A1C, 0x6F6D6A2E, 0x6F6D6A40, 0x6F6D6A52, 0x6F6D6A64]
        check(f"S1.{tag}.extent", len(seq) == n_expect and tail_ok and tbl == tbl_want,
              f"真体 [{hex(va)},{hex(end)}) {end-va}B/{len(seq)}·尾 ret 8 @ {last[0]:#x}·"
              f"后邻＝跳表数据区 [0x6f6d6a7c,0x6f6d6aa4) 40B＝10 dword 机器读 "
              f"{' '.join(hex(x) for x in tbl)}＝**真界勘正笔＝R201「212B」惯例 extent 吞表·真体 "
              f"172B＋数据区（历史节原文不回改·本刀正引·六站 0x6f6d6a13..6a6d 全落真体）**")
        continue
    prologue = rb(va, 2)
    nonstd = tag == "7521b0" and prologue == b"\x57\xe8"
    pad_ok = nxt[0] == 0xCC
    check(f"S1.{tag}.extent", len(seq) == n_expect and tail_ok and pad_ok
          and (rb(va, 3) == b"\x55\x8b\xec" or nonstd),
          f"[{hex(va)},{hex(end)}) {end-va}B/{len(seq)}·"
          f"{'55 8b ec 序言' if not nonstd else '非标序言 57 e8（push edi; call）'}·"
          f"尾 ret {last[3]} @ {last[0]:#x}·后邻垫 cc 起（{nxt.hex()}…）＝真界闭")

# ---------- D1 FUN_6f6c7600 own-body＝kind-3 行全扫双值匹配列表登记器（死码候选） ----------
emit("")
emit("[D1] FUN_6f6c7600 own-body＝kind-3 行全扫→canonical 名/双值→列表命中登记器（死码候选）")
seq1 = dis_dump(*BODIES["c7600"][:2], "D1")
check("D1a.insn_count", len(seq1) == 115,
      f"{len(seq1)} 条指令（单出口 ret 4 @0x6f6c7772·尾 jmp 0x6f6c7739 环回站 @0x6f6c779c）·"
      "cookie 帧 0x6fb6a774·thiscall (ecx=[ebp-0x610], [ebp+8]=列表 {+4 count/+8 ptr stride 8})")
bad1 = pins(0x6F6C7600, 0x6F6C779E, {
    0x6F6C7609: ("mov", "eax, dword ptr [0x6fb6a774]"),       # cookie（e0281 join）
    0x6F6C761D: ("call", "0x6f6db420"),                       # 工作带取（零在档新登记 callee）
    0x6F6C7626: ("call", "0x6f6dd650"),                       # 行数（R199 既档 join）
    0x6F6C7643: ("call", "0x6f6cabe0"),                       # 行 4CC id getter（D4c 站谱 0x6f6c7643）
    0x6F6C764D: ("call", "0x6f6e6090"),                       # 字段显示名读封装（e0340 增补二十四① own-body·18 站表含本站）
    0x6F6C7652: ("cmp", "eax, 3"),                            # kind==3 门
    0x6F6C765E: ("call", "0x6f6cadf0"),                       # 值非零门（零在档 callee）
    0x6F6C767A: ("call", "0x6f6de470"),                       # 名取 buf1 0x104（零在档 callee）
    0x6F6C76C4: ("call", "0x6f6cae10"),                       # canonical 名装配（e0340 增补二十四④ own-body 183B join）
    0x6F6C76DD: ("call", "0x6f6d5df0"),                       # 名对判（既档带 join）
    0x6F6C7708: ("call", "0x6f6d0c30"),                       # 展开链（e0337 join）
    0x6F6C7713: ("call", "0x6f6d0fa0"),                       # 取值尾（e0211/e0311/e0321 join）
    0x6F6C7727: ("cmp", "eax, dword ptr [ecx]"),              # 列表扫描 {+4 count/+8 ptr}
    0x6F6C7750: ("call", "0x6f6e48f0"),                       # 未命中登记（e0337 join）
    0x6F6C778A: ("call", "0x6f6d0a10"),                       # 命中写表（零在档 callee）
    0x6F6C7795: ("mov", "dword ptr [ecx + 8], 1"),            # [this+8]=1 旗
    0x6F6C779C: ("jmp", "0x6f6c7739"),                        # 环回
    0x6F6C776A: ("call", "0x6f771125"),                       # cookie check
    0x6F6C7772: ("ret", "4"),
})
check("D1b.pins", not bad1, "关键站钉值全符（19 站）" if not bad1 else "漂移站 " + hl(bad1))
e8_1, e9_1, dw_1 = census(0x6F6C7600)
check("D1c.dead", not e8_1 and not e9_1 and not dw_1,
      "E8 0＋E9 0＋全节 dword 0＝三通道零引用＝**死码候选（带界·零直调零尾跳零表引用）**·"
      "运行期判别归他机沿留（R199 cb7e0/R203 ca920 同族登记形）")

# ---------- D2 FUN_6f6cb570 own-body＝id→行柄反查 ----------
emit("")
emit("[D2] FUN_6f6cb570 own-body＝行扫 cabe0→c8280(id,1) 键比对→命中返行柄/0（id 反查器）")
seq2 = dis_dump(*BODIES["cb570"][:2], "D2")
check("D2a.insn_count", len(seq2) == 39,
      f"{len(seq2)} 条指令（双出口 ret 4 @0x6f6cb5ad miss 臂/0x6f6cb5b9 命中臂）·"
      "thiscall (ecx=ebx=带, [ebp+8]=id 值)")
bad2 = pins(0x6F6CB570, 0x6F6CB5BC, {
    0x6F6CB579: ("call", "0x6f6dd650"),                       # 行数
    0x6F6CB589: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6cb589
    0x6F6CB596: ("call", "0x6f6c8280"),                       # 键查（band2-nines 既档 join）
    0x6F6CB59B: ("cmp", "eax, dword ptr [ebp + 8]"),          # id 比对
    0x6F6CB5AD: ("ret", "4"),
    0x6F6CB5B9: ("ret", "4"),
})
check("D2b.pins", not bad2, "关键站钉值全符（6 站）" if not bad2 else "漂移站 " + hl(bad2))
e8_2, e9_2, dw_2 = census(0x6F6CB570)
check("D2c.caller", e8_2 == [0x6F6FDBEA] and not e9_2 and not dw_2
      and host_ok(0x6F6FDBEA, 0x6F6FDA80, 0x6F6FDD66),
      "E8 直调恰 1 站 0x6f6fdbea＋E9 0＋dword 0·宿主 FUN_6f6fda80 [0x6f6fda80,0x6f6fdd66) 574B"
      "（R187 纹理解析域宿主谱既档点名·own-body 沿留）＝**id 值→行柄反查器（cabe0 行柄→c8280 "
      "(柄,1) 键==id 命中返柄/0·cb7e0 名域查重链的逆查姊妹形）**")

# ---------- D3 FUN_6f6cd880 own-body＝id 集合→行柄收集器（死码候选） ----------
emit("")
emit("[D3] FUN_6f6cd880 own-body＝行扫 c8280 键∈入参集合→行柄 push 收集（死码候选）")
seq3 = dis_dump(*BODIES["cd880"][:2], "D3")
check("D3a.insn_count", len(seq3) == 94,
      f"{len(seq3)} 条指令（单出口 ret 8 @0x6f6cd975）·thiscall (ecx=esi=带, [ebp+8]=集合 "
      "{+4 count/+8 ptr}, [ebp+0xc]=out 容器 {+0 cap/+4 count/+8 base/+0xc 粒度})")
bad3 = pins(0x6F6CD880, 0x6F6CD978, {
    0x6F6CD88E: ("call", "0x6f6dd650"),                       # 行数
    0x6F6CD8B8: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6cd8b8
    0x6F6CD8C5: ("call", "0x6f6c8280"),                       # 键查
    0x6F6CD8E0: ("cmp", "dword ptr [ecx], eax"),              # 集合扫描 stride 4
    0x6F6CD8FF: ("cmp", "esi, 0x40"),                         # 步长门（0x40 上限）
    0x6F6CD921: ("cmovb", "ecx, eax"),                        # 钳 1
    0x6F6CD936: ("div", "ecx"),                               # 对齐（R480 34d9a0 步长规整形）
    0x6F6CD943: ("call", "0x6f060920"),                       # 容器 grow（e0020/e0060 族既档 join）
    0x6F6CD95D: ("mov", "dword ptr [edx], eax"),              # push 行柄
    0x6F6CD975: ("ret", "8"),
})
check("D3b.pins", not bad3, "关键站钉值全符（10 站）" if not bad3 else "漂移站 " + hl(bad3))
e8_3, e9_3, dw_3 = census(0x6F6CD880)
check("D3c.dead", not e8_3 and not e9_3 and not dw_3,
      "E8 0＋E9 0＋全节 dword 0＝三通道零引用＝**死码候选（带界）**＝id 集合→行柄收集器"
      "（0x40 pow2 步长规整 grow push·R480 34d9a0 步长规整器同款机器形·运行期判别归他机）")

# ---------- D4 FUN_6f6cfc00 own-body＝两列极值 max+1 计数器（死码候选） ----------
emit("")
emit("[D4] FUN_6f6cfc00 own-body＝行扫两列值极值→返 max+1（死码候选）")
seq4 = dis_dump(*BODIES["cfc00"][:2], "D4")
check("D4a.insn_count", len(seq4) == 39,
      f"{len(seq4)} 条指令（单出口裸 ret @0x6f6cfc5b）·thiscall (ecx=ebx=带)")
bad4 = pins(0x6F6CFC00, 0x6F6CFC5C, {
    0x6F6CFC0B: ("call", "0x6f6dd650"),                       # 行数
    0x6F6CFC16: ("call", "0x6f705380"),                       # 初值取（R202 SDB2C 既档点名 join）
    0x6F6CFC28: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6cfc28
    0x6F6CFC33: ("call", "0x6f6cd230"),                       # 列值①（零在档 callee）
    0x6F6CFC42: ("call", "0x6f6cd800"),                       # 列值②（零在档 callee）
    0x6F6CFC49: ("cmovg", "edi, eax"),                        # 极值
    0x6F6CFC52: ("lea", "eax, [edi + 1]"),                    # 返 max+1
    0x6F6CFC5B: ("ret", ""),
})
check("D4b.pins", not bad4, "关键站钉值全符（8 站）" if not bad4 else "漂移站 " + hl(bad4))
e8_4, e9_4, dw_4 = census(0x6F6CFC00)
check("D4c.dead", not e8_4 and not e9_4 and not dw_4,
      "E8 0＋E9 0＋全节 dword 0＝三通道零引用＝**死码候选（带界）**＝两列极值 max+1 计数器"
      "（0f705380 初值→cd230/cd800 两列 cmovg 极值·运行期判别归他机）")

# ---------- D5 FUN_6f6cfc90 拆段走查＝WEUStringList 行名→列号 finder ----------
emit("")
emit("[D5] FUN_6f6cfc90 782B 拆段走查＝WE 旗门快路名域查＋慢路全表行扫列号 finder（余段沿留）")
seq5 = dis_dump(0x6F6CFC90, 0x6F6CFD50, "D5a")
check("D5a.front", len(seq5) == 60,
      f"{len(seq5)} 条指令 [0x6f6cfc90,0x6f6cfd50) 前段（SEH＋cookie 帧·快路＋慢路入口）·"
      "余段 [0x6f6cfd50,0x6f6cff7b) 行扫环与尾板 SEQ 沿留另批成段")
bad5 = pins(0x6F6CFC90, 0x6F6CFF9E, {
    0x6F6CFC95: ("push", "0x6f930f7b"),                       # SEH handler 域
    0x6F6CFCB2: ("push", "esi"),
    0x6F6CFCCB: ("cmp", "dword ptr [0x6fbed448], eax"),       # WE 旗门（e0134 既档 join）
    0x6F6CFCE7: ("call", "0x6f6c6870"),                       # [esi+0x38] 惰建（零在档 callee）
    0x6F6CFCFF: ("call", "0x6f1205d4"),                       # Storm!578 拼名（e0053⑧ join）
    0x6F6CFD11: ("call", "0x6f6de8d0"),                       # [esi+0x64] 名域查（storm590-hostsweep join）
    0x6F6CFD2C: ("call", "0x6f6c8d20"),                       # 4CC→LE 键（增补五十五 A join）
    0x6F6CFD3C: ("call", "0x6f6cc790"),                       # 列查（e0340 join）
    0x6F6CFD4B: ("call", "0x6f6cb5e0"),                       # 加列（e0229/e0340 join）
    0x6F6CFD5F: ("call", "dword ptr [eax + 8]"),              # vt slot2
    0x6F6CFD74: ("call", "dword ptr [edx + 4]"),              # vt slot1
    0x6F6CFD7F: ("call", "0x6f6dd650"),                       # 行数
    0x6F6CFDA3: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6cfda3
    0x6F6CFDAD: ("call", "0x6f6cb3b0"),                       # 型 id 门（e0229/e0340 join）
    0x6F6CFDE3: ("call", "dword ptr [eax + 0x38]"),           # vt slot14
    0x6F6CFE4C: ("call", "0x6f6cae10"),                       # canonical 名装配（e0340 ④ join）
    0x6F6CFE63: ("call", "0x6f120682"),                       # Storm!509 0x7fffffff 比对（R201 D3 join）
    0x6F6CFE7A: ("call", "0x6f6d0090"),                       # 自定义表查址（e0340 增补二十三② own-body join）
    0x6F6CFE8C: ("call", "0x6f6de410"),                       # 槽号（e0340 增补二十四 join）
    0x6F6CFEA9: ("call", "0x6f6de580"),                       # 槽验（e0340 join）
    0x6F6CFF15: ("call", "0x6f6d02f0"),                       # 名串取（e0249/e0313/e0340 join）
    0x6F6CFF55: ("call", "0x6f7057e0"),                       # WEUStringListEntry 构造（零在档 callee）
    0x6F6CFF74: ("call", "0x6f1205ce"),                       # Storm!403 释放 tag '.?AUWEUStringListEntry@@'
    0x6F6CFF93: ("call", "0x6f771125"),                       # cookie check
    0x6F6CFF9B: ("ret", "8"),
})
check("D5b.pins", not bad5, "关键站钉值全符（25 站）" if not bad5 else "漂移站 " + hl(bad5))
s51 = rb(0x6FA5316C, 8)
s52 = rb(0x6FBB2C40, 32).split(b"\x00")[0]
check("D5c.strings", s51.startswith(b"[%s]%s") and s52 == b".?AUWEUStringListEntry@@",
      f"机器读 0x6fa5316c={s51.split(b'\x00')[0]!r}（'[%s]%s' 拼名 fmt）／0x6fbb2c40={s52!r}"
      "（WEUStringListEntry RTTI 名＝Storm!403 释放标签·miss 臂 push -2）＝**WEUStringList 行名→"
      "列号 finder：[0x6fbed448] WE 旗门==0（游戏态）→Storm!578 '[%s]%s' 拼名→[esi+0x64] 名域查"
      "（0f6de8d0）载荷/[eax+0x18] 或 −1 快路；≠0（WE 态）→4CC 键（0f6c8d20）→列查（0f6cc790）"
      "＋miss 加列（0f6cb5e0）→全表行扫（cabe0→cb3b0 型门→cae10 canonical 名→Storm!509 "
      "0x7fffffff 比对→0f6d0090/0f6de410 槽号→0f6de580 槽验）→列号 1 基返（ebx+1）／miss "
      "0f6d02f0→0f7057e0→Storm!403 '.?AUWEUStringListEntry@@' −2 释放臂**")
e8_5, e9_5, dw_5 = census(0x6F6CFC90)
check("D5d.caller", e8_5 == [0x6F6D06DE] and e9_5 == [0x6F690852] and not dw_5
      and host_ok(0x6F6D06DE, 0x6F6D0690, 0x6F6D0733)
      and host_ok(0x6F690852, 0x6F690840, 0x6F690857),
      "E8 直调恰 1 站 0x6f6d06de＋E9 尾跳恰 1 站 0x6f690852＋dword 0＝宿主双归属＝①FUN_6f6d0690 "
      "[0x6f6d0690,0x6f6d0733) 163B（e0281-oecal 既档点名·own-body 沿留）②FUN_6f690840 "
      "[0x6f690840,0x6f690857) 23B 尾跳桩（hudbd-backdrop 既档点名）＝活面双入口")

# ---------- D6 FUN_6f6d18d0 own-body＝行集重建器 ----------
emit("")
emit("[D6] FUN_6f6d18d0 own-body＝'.I' tag Storm!403 释放旧集→三 dword 清零→值匹配行柄收集")
seq6 = dis_dump(*BODIES["d18d0"][:2], "D6")
check("D6a.insn_count", len(seq6) == 87,
      f"{len(seq6)} 条指令（单出口 ret 8 @0x6f6d19b6）·thiscall (ecx=esi=带, [ebp+8]=值, "
      "[ebp+0xc]=out 容器 {+0 cap/+4 count/+8 base/+0xc 粒度})")
bad6 = pins(0x6F6D18D0, 0x6F6D19B9, {
    0x6F6D18EC: ("push", "0x6fb7b868"),                       # '.I' tag（机器读 2 字符标签）
    0x6F6D18F2: ("call", "0x6f1205ce"),                       # Storm!403 释放旧集
    0x6F6D18F9: ("mov", "dword ptr [edi], 0"),                # 容器三 dword 清零
    0x6F6D18FF: ("mov", "dword ptr [edi + 4], 0"),
    0x6F6D1906: ("mov", "dword ptr [edi + 8], 0"),
    0x6F6D190D: ("call", "0x6f6dd650"),                       # 行数
    0x6F6D1923: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6d1923
    0x6F6D1930: ("call", "0x6f6d1810"),                       # 列值取（band2-nines 既档点名）
    0x6F6D1935: ("cmp", "eax, dword ptr [ebp + 8]"),          # 值匹配门
    0x6F6D198A: ("call", "0x6f060920"),                       # 容器 grow
    0x6F6D19A4: ("mov", "dword ptr [edx], eax"),              # push 行柄
    0x6F6D19B6: ("ret", "8"),
})
check("D6b.pins", not bad6, "关键站钉值全符（12 站）" if not bad6 else "漂移站 " + hl(bad6))
e8_6, e9_6, dw_6 = census(0x6F6D18D0)
check("D6c.caller", e8_6 == [0x6F6C009B, 0x6F7230D1, 0x6F72F6A4] and not e9_6 and not dw_6
      and host_ok(0x6F6C009B, 0x6F6BFFA0, 0x6F6C01F8)
      and host_ok(0x6F7230D1, 0x6F722F80, 0x6F723162)
      and host_ok(0x6F72F6A4, 0x6F72F640, 0x6F72F6DE),
      "E8 直调恰 3 站 {0x6f6c009b∈FUN_6f6bffa0 600B〔e0252 既档 CTerrainDB ctor join〕/"
      "0x6f7230d1∈FUN_6f722f80 482B（band2/geoset 既档点名）/0x6f72f6a4∈FUN_6f72f640 158B"
      "（terrain 既档带）}＋E9 0＋dword 0＝**行集重建器 own-body 体级闭合（旧集 '.I' tag "
      "Storm!403 释放→容器清零→cabe0→0f6d1810 列值==arg 收集行柄 push·band2-nines「terrain "
      "字母路径重建」既档名 join 体级化）**")

# ---------- D7 FUN_6f6d69d0 真体 own-body＝族号→容器行柄 getter 分派带 ----------
emit("")
emit("[D7] FUN_6f6d69d0 真体 172B/49＋跳表数据区 40B＝族号→[this+0x4d0..0x4ec] 容器行柄 getter 分派带")
seq7 = dis_dump(*BODIES["d69d0"][:2], "D7")
check("D7a.insn_count", len(seq7) == 49,
      f"{len(seq7)} 条指令（cmp eax,9 ja 默认臂＋jmp dword ptr [eax*4+0x6f6d6a7c] 跳表分派·"
      "九臂 thiscall 转发 5d c2 08 00 形·default xor eax/ret 8）")
bad7 = pins(0x6F6D69D0, 0x6F6D6A7C, {
    0x6F6D69D6: ("cmp", "eax, 9"),                            # 族号界门
    0x6F6D69DF: ("jmp", "dword ptr [eax*4 + 0x6f6d6a7c]"),    # 跳表分派
    0x6F6D69E9: ("mov", "ecx, dword ptr [ecx + 0x4d0]"),      # 容器域 [+0x4d0]（cases {0,1,2} 共享）
    0x6F6D69EF: ("call", "0x6f6cac30"),                       # 两带行柄 H（e0281 事实① join）
    0x6F6D69FB: ("mov", "ecx, dword ptr [ecx + 0x4d4]"),      # [+0x4d4]（case 3）
    0x6F6D6A0D: ("mov", "ecx, dword ptr [ecx + 0x4d8]"),      # [+0x4d8]（cases {4..9} 起）
    0x6F6D6A13: ("call", "0x6f6cabe0"),                       # 站谱 0x6f6d6a13
    0x6F6D6A6D: ("call", "0x6f6cabe0"),                       # case 9 臂（站 0x6f6d6a6d）
    0x6F6D6A76: ("xor", "eax, eax"),                          # default 臂
    0x6F6D6A79: ("ret", "8"),
})
check("D7b.pins", not bad7, "关键站钉值全符（10 站）" if not bad7 else "漂移站 " + hl(bad7))
tbl7 = list(struct.unpack("<10I", rb(0x6F6D6A7C, 40)))
tbl_want = [0x6F6D69E6, 0x6F6D69E6, 0x6F6D69E6, 0x6F6D69F8, 0x6F6D6A0A,
            0x6F6D6A1C, 0x6F6D6A2E, 0x6F6D6A40, 0x6F6D6A52, 0x6F6D6A64]
check("D7c.jumptable", tbl7 == tbl_want,
      "跳表 10 dword 机器读 {0x6f6d69e6×3→[+0x4d0]·cac30 臂；0x6f6d69f8→[+0x4d4]·cac30；"
      "0x6f6d6a0a..0x6f6d6a64→[+0x4d8..+0x4ec]·cabe0 臂×6}＝e0281 定谳F「[总管+0x4d0..0x4ec] "
      "槽×族映射」既档机器对合（族 {0,1,2} 共享 +0x4d0／族 3→+0x4d4／族 {4..9}→+0x4d8..+0x4ec）"
      "＝**族号→容器行柄 getter 分派带 own-body 体级闭合（e0281 定谳H 走查器 FUN_6f6d5f60 七站"
      "谱「行柄 FUN_6f6d69d0」既档名 join 体级化）**·真界勘正笔＝R201「212B」实为真体 172B/49＋"
      "数据区 40B（历史节原文不回改）")
e8_7, e9_7, dw_7 = census(0x6F6D69D0)
check("D7d.caller", e8_7 == [0x6F6D5FA4] and not e9_7 and not dw_7
      and host_ok(0x6F6D5FA4, 0x6F6D5F60, 0x6F6D607B),
      "E8 直调恰 1 站 0x6f6d5fa4＋E9 0＋dword 0·宿主 FUN_6f6d5f60 [0x6f6d5f60,0x6f6d607b) 283B"
      "＝e0281 定谳H「预缓存走查器」既档 extent 机器对合（R204 d6530 census 宿主同体 join）＝活面")

# ---------- D8 FUN_6f71d460 own-body＝CCliffDB 行预载走查器 ----------
emit("")
emit("[D8] FUN_6f71d460 own-body＝CCliffDB 单例→行扫→值门→行构造（89B 姊妹①）")
seq8 = dis_dump(*BODIES["71d460"][:2], "D8")
check("D8a.insn_count", len(seq8) == 41,
      f"{len(seq8)} 条指令（单出口裸 ret @0x6f71d4b8）·裸帧（零 cookie）·无参 thiscall")
bad8 = pins(0x6F71D460, 0x6F71D4B9, {
    0x6F71D465: ("call", "0x6f7013f0"),                       # CCliffDB 单例惰建（e0300:577/w3-contract 既档 join）
    0x6F71D473: ("call", "0x6f6dd650"),                       # 行数
    0x6F71D485: ("call", "0x6f6cabe0"),                       # 站谱 0x6f71d485
    0x6F71D493: ("call", "0x6f6cd150"),                       # 行值取（零在档 callee）
    0x6F71D49A: ("call", "0x6f029b80"),                       # 门（e0256/e0279/e0328 既档 join）
    0x6F71D4A7: ("call", "0x6f7190b0"),                       # CliffTypes 行构造（R201 真界勘正既档 join）
    0x6F71D4B8: ("ret", ""),
})
check("D8b.pins", not bad8, "关键站钉值全符（7 站）" if not bad8 else "漂移站 " + hl(bad8))
e8_8, e9_8, dw_8 = census(0x6F71D460)
check("D8c.caller", e8_8 == [0x6F70C56C, 0x6F73F2DF] and not e9_8 and not dw_8
      and host_ok(0x6F70C56C, 0x6F70BE00, 0x6F70C9A6)
      and host_ok(0x6F73F2DF, 0x6F73F2D0, 0x6F73F2EE),
      "E8 直调恰 2 站 {0x6f70c56c∈FUN_6f70be00 2982B 大体（63 处既档点名带）/0x6f73f2df∈"
      "FUN_6f73f2d0 [0x6f73f2d0,0x6f73f2ee) 30B 三连锁桩（零在档新登记·call/call/E9 尾跳形）}"
      "＋E9 0＋dword 0＝**CCliffDB 行预载走查器（0f7013f0 单例→行扫 cabe0→0f6cd150 值→0f029b80 "
      "门→0f7190b0〔R201「行构造 FUN_6f7190b0 真界 201B」勘正既档 join〕·e0300:577「miss="
      "0f7013f0 CCliffDB 单例＋0f7190b0 CliffTypes」既档点名链体级化）**")

# ---------- D9 FUN_6f73dfa0 own-body＝CTerrainDB 行预载走查器 ----------
emit("")
emit("[D9] FUN_6f73dfa0 own-body＝CTerrainDB 单例→行扫→值门→行构造（89B 姊妹②·与①同构）")
seq9 = dis_dump(*BODIES["73dfa0"][:2], "D9")
check("D9a.insn_count", len(seq9) == 41,
      f"{len(seq9)} 条指令（单出口裸 ret @0x6f73dff8）·裸帧（零 cookie）·与 D8 逐站同构形差＝"
      "单例/值取/行构造三点换形")
bad9 = pins(0x6F73DFA0, 0x6F73DFF9, {
    0x6F73DFA5: ("call", "0x6f705cc0"),                       # CTerrainDB 单例惰建（e0252:34 既档 join）
    0x6F73DFB3: ("call", "0x6f6dd650"),                       # 行数
    0x6F73DFC5: ("call", "0x6f6cabe0"),                       # 站谱 0x6f73dfc5
    0x6F73DFD3: ("call", "0x6f6cd230"),                       # 行值取（零在档 callee）
    0x6F73DFDA: ("call", "0x6f029b80"),                       # 门（同 D8）
    0x6F73DFE7: ("call", "0x6f719180"),                       # 行构造姊妹体（R201 既档 extent join）
    0x6F73DFF8: ("ret", ""),
})
check("D9b.pins", not bad9, "关键站钉值全符（7 站）" if not bad9 else "漂移站 " + hl(bad9))
e8_9, e9_9, dw_9 = census(0x6F73DFA0)
check("D9c.caller", e8_9 == [0x6F70C571, 0x6F73F2E4] and not e9_9 and not dw_9
      and host_ok(0x6F70C571, 0x6F70BE00, 0x6F70C9A6)
      and host_ok(0x6F73F2E4, 0x6F73F2D0, 0x6F73F2EE),
      "E8 直调恰 2 站 {0x6f70c571∈FUN_6f70be00/0x6f73f2e4∈FUN_6f73f2d0 三连锁桩第二站}＋E9 0＋"
      "dword 0＝**CTerrainDB 行预载走查器（0f705cc0 CTerrainDB 单例〔e0252:34/35 既档 join〕→"
      "0f6cd230 值→0f719180 行构造姊妹体〔R201「171B 行构造姊妹体」既档 extent join·e0134:109 "
      "AGILE_TYPE_DATA 惰建链同件〕）＝D8 逐站同构姊妹②**")

# ---------- D10 FUN_6f742f20 own-body＝CWaterDB 行预载走查器 ----------
emit("")
emit("[D10] FUN_6f742f20 own-body＝CWaterDB 单例→行扫→值门→行构造（89B 姊妹③·同构）")
seqa = dis_dump(*BODIES["742f20"][:2], "D10")
check("D10a.insn_count", len(seqa) == 41,
      f"{len(seqa)} 条指令（单出口裸 ret @0x6f742f78）·裸帧（零 cookie）·与 D8/D9 逐站同构形差")
bad_a = pins(0x6F742F20, 0x6F742F79, {
    0x6F742F25: ("call", "0x6f7064d0"),                       # CWaterDB 单例惰初始化（e0281 事实②④既档 join）
    0x6F742F33: ("call", "0x6f6dd650"),                       # 行数
    0x6F742F45: ("call", "0x6f6cabe0"),                       # 站谱 0x6f742f45
    0x6F742F53: ("call", "0x6f6cd2d0"),                       # 行值取（零在档 callee）
    0x6F742F5A: ("call", "0x6f029b80"),                       # 门（同 D8/D9）
    0x6F742F67: ("call", "0x6f719230"),                       # 第三行构造（零在档 extent 新钉）
    0x6F742F78: ("ret", ""),
})
check("D10b.pins", not bad_a, "关键站钉值全符（7 站）" if not bad_a else "漂移站 " + hl(bad_a))
e8_a, e9_a, dw_a = census(0x6F742F20)
check("D10c.caller", e8_a == [0x6F70C576] and e9_a == [0x6F73F2E9] and not dw_a
      and host_ok(0x6F70C576, 0x6F70BE00, 0x6F70C9A6)
      and host_ok(0x6F73F2E9, 0x6F73F2D0, 0x6F73F2EE),
      "E8 直调恰 1 站 0x6f70c576∈FUN_6f70be00＋E9 尾跳恰 1 站 0x6f73f2e9∈FUN_6f73f2d0 三连锁桩"
      "第三站（尾跳收尾形）＋dword 0＝**CWaterDB 行预载走查器（0f7064d0 CWaterDB 单例〔e0281 "
      "事实②④既档 join〕→0f6cd2d0 值→0f719230 第三行构造〔零在档·本刀 extent 新钉 own-body "
      "沿留〕）＝D8/D9 同构姊妹③·三桩站 0x6f73f2df/e4/e9 连发＝一宿主三连锁（call/call/E9 尾跳）**")

# ---------- D11 FUN_6f73d020 拆段走查＝CTerrainTexture 变体表重映射写方 ----------
emit("")
emit("[D11] FUN_6f73d020 1739B 拆段走查＝变体表低/高半字节重映射写方体级（余段沿留）")
seqb = dis_dump(0x6F73D020, 0x6F73D0B0, "D11a")
check("D11a.front", len(seqb) == 34,
      f"{len(seqb)} 条指令 [0x6f73d020,0x6f73d0b0) 前段（SEH＋cookie 帧＋0f7275b0 vec init＋"
      "[esi+4] 恒等门→返 0 臂）·余段 [0x6f73d0ec,0x6f73d6e8) SEQ 沿留另批成段")
bad_b = pins(0x6F73D020, 0x6F73D6EB, {
    0x6F73D025: ("push", "0x6f93300c"),                       # SEH handler 域
    0x6F73D098: ("call", "0x6f7275b0"),                       # vec init（e0252/e0299 既档 join）
    0x6F73D0AC: ("cmp", "eax, ebx"),                          # 恒等门（[esi+4]==count 且逐 dword 等→返 0）
    0x6F73D0FD: ("push", "0x6fa59270"),                       # WorldEdit 源路径串
    0x6F73D104: ("call", "0x6f120628"),                       # Storm!#401 alloc (0x28, 路径串, 0x61, 0)
    0x6F73D13A: ("call", "0x6f13d350"),                       # 拷贝①（既档 join）
    0x6F73D16D: ("call", "0x6f13d350"),                       # 拷贝②
    0x6F73D182: ("call", "0x6f70ca10"),                       # 既档 join
    0x6F73D192: ("call", "0x6f6eb7e0"),                       # 登记（e0252/e0314 join）
    0x6F73D199: ("call", "0x6f71d3d0"),                       # 条目释放读写（e0134:165 既档 join）
    0x6F73D1B8: ("call", "0x6f713e40"),                       # fourCC 回写（e0134:165 既档 join）
    0x6F73D23B: ("call", "0x6f02a6e0"),                       # vec grow（e0328 族既档 join）
    0x6F73D26F: ("call", "0x6f6c9520"),                       # 拷贝（零在档 callee）
    0x6F73D29F: ("cmp", "al, 0xf"),                           # 低半字节 0xf 跳过门
    0x6F73D2BE: ("xor", "byte ptr [ecx + 8], al"),            # tile 低半字节变体索引重映射写站
    0x6F73D2CB: ("and", "byte ptr [ecx + 8], 0xf0"),          # 越界清低半字节站
    0x6F73D35E: ("call", "0x6f060920"),                       # vec grow（e0020 族既档 join）
    0x6F73D3A3: ("call", "0x6f721340"),                       # 既档点名（e0212d15/geoset-cliff）
    0x6F73D3A8: ("call", "0x6f7013f0"),                       # CCliffDB 单例（同 D8）
    0x6F73D3D7: ("call", "0x6f6cabe0"),                       # 站谱 0x6f73d3d7
    0x6F73D412: ("call", "0x6f6c8280"),                       # 键查（条目 fourCC 比对·[edi+0xf4] 0x10 步进）
    0x6F73D445: ("call", "0x6f722980"),                       # 既档点名（e0300/band2）
    0x6F73D4EB: ("call", "0x6f02a6e0"),                       # vec grow
    0x6F73D547: ("call", "0x6f6c8310"),                       # 名取（band2 既档 join）
    0x6F73D593: ("call", "0x6f12070c"),                       # Storm!508 0x7fffffff 比对（e0300:4057 join）
    0x6F73D5B8: ("mov", "dword ptr [eax], esi"),              # 名→索引映射写站
    0x6F73D626: ("mov", "byte ptr [ebx + esi + 0xa], cl"),    # tile 高半字节变体索引重映射写站
    0x6F73D640: ("call", "0x6f73f0c0"),                       # 既档点名（e0134-terrain-water）
    0x6F73D64C: ("call", "0x6f73ed70"),                       # 块旗 or 体 0x8000（e0300:275 既档 16 站表含本站）
    0x6F73D651: ("or", "dword ptr [edi + 0x974], 1"),         # 脏旗①
    0x6F73D663: ("mov", "dword ptr [edi + 0x938], 1"),        # 脏旗②
    0x6F73D67B: ("call", "0x6f1205ce"),                       # Storm!403 释放 tag '.H'
    0x6F73D694: ("call", "0x6f1205ce"),                       # Storm!403 释放 tag '.I'
    0x6F73D6AD: ("call", "0x6f1205ce"),                       # Storm!403 释放 tag '.H'
    0x6F73D6C6: ("call", "0x6f1205ce"),                       # Storm!403 释放 tag '.I'
    0x6F73D6E8: ("ret", "8"),
})
check("D11b.pins", not bad_b, "关键站钉值全符（36 站）" if not bad_b else "漂移站 " + hl(bad_b))
s11 = rb(0x6FA59270, 128).split(b"\x00")[0]
check("D11c.strings", s11.startswith(b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/"),
      f"机器读 0x6fa59270={s11!r}（WorldEdit 构建机源路径串·Storm!#401 alloc 调试标签 (size 0x28, "
      "file, line 0x61)）＝**CTerrainTexture 变体表重映射写方体级闭合：恒等门→Storm!#401 调试分配"
      "新记录→双 0f13d350 拷贝→0f6eb7e0 登记→0f71d3d0/0f713e40 条目 fourCC 域→tile 表 "
      "[edi+0xe0]（stride 0x1c·byte[+8]）低半字节重映射（vec[idx]∉{0xf,−1}→xor 写站／idx≥"
      "[edi+0xf0]→and 0xf0 清）→[edi+0x130]（0x150 stride）表＋CCliffDB 行扫（cabe0→c8280 "
      "fourCC 比对→0f722980）→名映射 vec3（0f6c8310＋Storm!508）→tile 高半字节重映射写站→"
      "0f73f0c0/0f73ed70(0x8000)〔e0300:275 块旗体既档 16 站表含本站 0x6f73d64c〕→or "
      "[edi+0x974],1＋[edi+0x938],1 脏旗对→四 vec Storm!403 释放 tag {'.H','.I'} 机器读**"
      "·e0134 ⑤TerrainTexture 条目域既档 join 体级化（余段 [0x6f73d0ec..d6e8) SEQ 沿留）")
e8_b, e9_b, dw_b = census(0x6F73D020)
check("D11d.caller", e8_b == [0x6F72F6B1, 0x6F736199, 0x6F73E3F9] and not e9_b and not dw_b
      and host_ok(0x6F72F6B1, 0x6F72F640, 0x6F72F6DE)
      and host_ok(0x6F736199, 0x6F736190, 0x6F7361A4)
      and host_ok(0x6F73E3F9, 0x6F73E3F0, 0x6F73E404),
      "E8 直调恰 3 站 {0x6f72f6b1∈FUN_6f72f640 158B（与 D6 站 0x6f72f6a4 同宿主·双 callee 一体"
      "消费）/0x6f736199∈FUN_6f736190 20B 桩（band2 既档点名）/0x6f73e3f9∈FUN_6f73e3f0 20B 桩"
      "（同带）}＋E9 0＋dword 0＝活面三入口（两桩 own-body 沿留）")

# ---------- D12 FUN_6f7521b0 own-body＝CDoodadDB 行遍历泵（非标序言·死码候选） ----------
emit("")
emit("[D12] FUN_6f7521b0 own-body＝CDoodadDB 单例→行扫 cabe0→无门直调遍历泵（非标序言·死码候选）")
seqc = dis_dump(*BODIES["7521b0"][:2], "D12")
check("D12a.insn_count", len(seqc) == 27,
      f"{len(seqc)} 条指令（单出口裸 ret @0x6f7521e9）·**非标序言 57 e8（push edi; call）＝"
      "R480 351080 push esi 非标序言族第三例（cc 块起点≠函数起点/真体以线性解码序言锚定）**")
bad_c = pins(0x6F7521B0, 0x6F7521EA, {
    0x6F7521B0: ("push", "edi"),                              # 非标序言
    0x6F7521B1: ("call", "0x6f702ac0"),                       # CDoodadDB getter（e0281 事实②既档 join）
    0x6F7521C0: ("call", "0x6f6dd650"),                       # 行数
    0x6F7521D3: ("call", "0x6f6cabe0"),                       # 站谱 0x6f7521d3
    0x6F7521DC: ("call", "0x6f74eb70"),                       # 无门直调（零在档 callee）
    0x6F7521E9: ("ret", ""),
})
check("D12b.pins", not bad_c, "关键站钉值全符（6 站）" if not bad_c else "漂移站 " + hl(bad_c))
e8_c, e9_c, dw_c = census(0x6F7521B0)
check("D12c.dead", not e8_c and not e9_c and not dw_c,
      "E8 0＋E9 0＋全节 dword 0＝三通道零引用＝**死码候选（带界·非标序言体）**＝CDoodadDB 行"
      "遍历泵（cabe0→0f74eb70 无值门直调·与 D8/D9/D10 姊妹形差＝无谓词门无行构造·运行期判别归"
      "他机沿留）")

# ---------- T FUN_6f6e7fa0 消费拓扑全图 ----------
emit("")
emit("[T] FUN_6f6e7fa0 四名分类器消费拓扑全图（R201 D3d 复钉＋上游两级机器读）")
e8_t, e9_t, dw_t = census(0x6F6E7FA0)
check("T.classifier", e8_t == [0x6F6CA8FF, 0x6F6CA94F] and not e9_t and not dw_t,
      "E8 直调恰 2 站 {0x6f6ca8ff∈FUN_6f6ca8d0（kind 0x12 getter·R201 ②）/0x6f6ca94f∈"
      "FUN_6f6ca920（kind 0x13 getter·R203 死码候选）}＋E9 0＋dword 0＝R201 D3d 零漂移复钉")
e8_u, e9_u, dw_u = census(0x6F6CA8D0)
check("T.ca8d0.up", e8_u == [0x6F6CB87A] and not e9_u and not dw_u,
      "kind 0x12 getter 唯一 E8 站 0x6f6cb87a∈FUN_6f6cb7e0 扫描环（R201 D2c 复钉·vt slot5 表"
      "外零 dword＝getter 非槽成员）")
e8_v, e9_v, dw_v = census(0x6F6CA920)
e8_w, e9_w, dw_w = census(0x6F6CB7E0)
check("T.deadchain", not e8_v and not e9_v and not dw_v
      and not e8_w and not e9_w and not dw_w,
      "ca920（R203 复钉）与 cb7e0（R199 死码候选既档·本刀机器读复钉）均 E8 0＋E9 0＋dword 0＝"
      "**消费拓扑全图定谳＝分类器静态可达面全链死带（6f6e7fa0←{ca8d0,ca920}；ca8d0←cb7e0←∅；"
      "ca920←∅）＝活面收缩为运行期判别（归他机沿留）·getter 族 kind {0x11/0x12/0x13} 三体静态"
      "入口唯一上游 cb7e0 本体零引用**")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R203 沿留①「cabe0 谱内十二件宿主 own-body（R201 既档 extent·域窗按需）＋FUN_6f6e7fa0 "
     "消费拓扑」＝本刀闭合：十二体 own-body＝c7600 414B/115（kind-3 行全扫双值匹配列表登记器·"
     "死码候选）＋cb570 76B/39（id→行柄反查·宿主 0f6fda80 574B）＋cd880 248B/94（id 集合→行柄"
     "收集器·死码候选）＋cfc00 92B/39（两列极值 max+1·死码候选）＋cfc90 782B/215 拆段（"
     "WEUStringList 行名→列号 finder·WE 旗门双路·活面 E8 0f6d0690 163B＋E9 尾跳桩 0f690840 "
     "23B）＋d18d0 233B/87（行集重建器·'.I' tag Storm!403 释放·CTerrainDB ctor 等三宿主）＋"
     "d69d0 真体 172B/49＋跳表 40B（族号→容器行柄 getter 分派带·e0281 定谳F/H 既档机器对合·"
     "宿主 0f6d5f60 预缓存走查器既档 extent 对合）＋89B 三姊妹（71d460 CCliffDB/73dfa0 "
     "CTerrainDB/742f20 CWaterDB 行预载走查器·同构三点换形·宿主 0f70be00 2982B＋0f73f2d0 30B "
     "三连锁桩）＋73d020 1739B/469 拆段（CTerrainTexture 变体表低/高半字节重映射写方·活面三"
     "入口）＋7521b0 58B/27（CDoodadDB 行遍历泵·非标序言 57 e8·死码候选）＝**R203 沿留①就此闭合**")
emit("  勘正/补钉四笔＝①d69d0 真界勘正＝R201「212B」惯例 extent 吞跳表数据区，真体 172B/49 "
     "＋数据区 40B（10 dword 机器读·六站全落真体·历史节原文不回改·「extent 尾 ret 后随跳转表"
     "数据」族新例）②死码候选四件新登记＝c7600/cd880/cfc00/7521b0（三通道零·带界·连同 cb7e0 "
     "复钉）③非标序言第三例＝7521b0 57 e8（push edi; call）形（R480 351080 push esi 族扩认）"
     "④三连锁桩 FUN_6f6d0690 宿主外新登记＝FUN_6f73f2d0 30B（call/call/E9 尾跳三站连发·零在"
     "档）＋FUN_6f736190/0f73e3f0 两 20B 桩 extent＝新宿主九件 extent 登记 own-body 沿留"
     "（0f6fda80 574B/0f6d0690 163B/0f690840 23B/0f6bffa0 600B〔e0252 CTerrainDB ctor 既档〕/"
     "0f722f80 482B/0f72f640 158B/0f70be00 2982B/0f73f2d0 30B/0f736190+0f73e3f0 20B×2）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R201 增补六十七（23 站谱 17 宿主 extent＋cabe0/ca970/ca8d0/e7fa0 own-body）＋"
     "R203 增补六十九（ca920 own-body·沿留①移交）＋R204 增补七十（0f6d5f60 d6530 census 宿主"
     "既档）＋e0281 事实①②④/定谳F/H（cac30 两带行柄/0f702ac0 CDoodadDB getter/0f7064d0 "
     "CWaterDB 单例/0f6d5f60 预缓存走查器 86 条 extent/[总管+0x4d0..0x4ec] 族映射带）＋e0340 "
     "增补二十四①④（0f6e6090 显示名封装 own-body·18 站表含 0x6f6c7600/0f6cae10 canonical 名"
     "装配 own-body）＋增补二十三②（0f6d0090 own-body）＋e0252:34/35（0f705cc0 CTerrainDB 单例/"
     "0f6bffa0 CTerrainDB ctor/0f7013f0 分发链尾站）＋e0300:577（0f7013f0 CCliffDB 单例＋0f7190b0 "
     "CliffTypes 行构造链）/e0300:275（0f73ed70 块旗体·16 站表含 0x6f73d64c）/e0300:4057（"
     "0x6f12070c=Storm!508）＋e0134:109（0f719180 AGILE_TYPE_DATA 惰建链）/e0134:163/165（"
     "0x6fbed448 WE 旗/TerrainTexture 条目域 16B/0f713e40 fourCC 回写/0f71d3d0）＋band2-nines"
     "（0f6c8280 键查/0f6d1810/0f6c8310/0f722980/0f736190·0f73e3f0）＋R199/R201（0f6dd650 行数/"
     "0f6c8d20 4CC→LE 键/0f771125 cookie/0f7190b0 真界勘正/0f719180 171B）＋e0053⑧（"
     "0x6f1205ce=Storm!403/0x6f1205d4=Storm!578/0x6f120628=Storm!#401 alloc）＋R201 D3（"
     "0x6f120682=Storm!509）＋e0020/e0060/e0328 族（0f060920/0f02a6e0 grow 对）＋e0337/e0211/"
     "e0311/e0321（0f6d0c30/0f6d0fa0/0f6e48f0）＋storm590-hostsweep（0f6de8d0）＋e0229/e0340"
     "（0f6cc790/0f6cb5e0/0f6cb3b0/0f6de410/0f6de580/0f6d02f0）＋R187 dtor 宿主谱（0f6fda80）"
     "＝零重证")
emit("  沿留移交（第 206 轮起·按需域窗）＝①两大体余段 SEQ＝FUN_6f6cfc90 [0x6f6cfd50,0x6f6cff7b) "
     "行扫环与尾板＋FUN_6f73d020 [0x6f73d0ec,0x6f73d6e8)（本刀 extent+census 级＋关键站钉值已"
     "钉·另批成段）②新宿主九件 own-body（0f6fda80 574B/0f6d0690 163B/0f690840 23B/0f6bffa0 "
     "600B/0f722f80 482B/0f72f640 158B/0f70be00 2982B/0f73f2d0 30B/0f736190+0f73e3f0 20B×2·"
     "extent 已钉）③零在档 callee own-body 按需＝0f6db420/0f6cadf0/0f6de470/0f6d0a10/0f6cd150/"
     "0f6cd230/0f6cd2d0/0f6cd800/0f6d1810（既档点名）/0f705380（R202 点名）/0f7057e0/0f6c9520/"
     "0f70ca10/0f721340/0f73f0c0/0f71d3d0（e0134 点名）/0f713e40（e0134 点名）/0f74eb70/0f6c6870"
     "④死码候选五件运行期判别＝c7600/cd880/cfc00/7521b0＋cb7e0（复钉·归运行期他机）⑤"
     "0f719230 第三行构造 own-body（extent 已钉）⑥'.H'/'.I' Storm!403 释放标签与 "
     "0x6f930f7b/0x6f93300c SEH handler 域业务名＝域窗按需＝承原样＝R203 沿留②（新宿主五件）＋"
     "R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 "
     "+0xb7＋R200 新增按需①④＝**本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按"
     "提交哈希（本提交）或台账 R205 节「R203 沿留①就此闭合」句核落库＝提交后收班**")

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
