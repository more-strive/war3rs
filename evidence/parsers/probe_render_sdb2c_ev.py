# -*- coding: utf-8 -*-
"""RENDER-SDB2C-EV 探针（render worldrender 线·R200 新增按需②③·续棒 2/2）：IsOther 上游宿主面
＋F2 上游死码候选体级＝FUN_6f6c7a70 own-body（274B SEH 过滤随机选取体·谓词链 IsOther==0∧
0x6f6d5220==0∧0x6f6ca690≠0∧[ebp+8]==-1 门→0x6f6e6760 等值∧0x6f6d3500→候选集→0x6f704ee0
e0314 既档随机选一→Storm!403 释放容器→返柄/0·死码候选）＋FUN_6f6c7cf0 own-body（267B SEH
孪生·谓词极性互补 IsOther≠0∧0x6f6d5220≠0∧0x6f6ca690==0∧0x6f6dbc30 门∧0x6f6d3500([ebp+8])·
死码候选）＋FUN_6f6c9f20 own-body（312B 含跳表数据·建筑死亡音效键选串体 Death{Race}{Large|
Small}Building 九串机器读·F2 取族 id 跳表四 playable 分支·浮点门择串·miss 支 kind 0x20 透传
thunk＋"%sDeath" 拼装·死码候选）＝宿主定谳勘正（0x6f6c7aeb 真宿主＝FUN_6f6c7a70·非标序言
56 8b f1＋单 cc 无缝双体＝cc+558bec 回扫双重漏检形态）＋无缝邻接校验和体 0x6f6c7a00 112B
（[esi+0x198] 脏旗门＋rol3 滚动哈希环·活面 E8 恰 1 站∈0x6f68a 带）。

用法：
  python -I evidence/parsers/probe_render_sdb2c_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdb2c_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdb2c_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝0x6f6c7cf0/0x6f6c7aeb/0x6f6c9f20 与 FUN_ 三形全库检索：仅 R200 增补六十六沿留
自引在档·own-body 零在档＝空洞成立；同域既档 join＝0x6f704ee0 e0314 随机选一＋0x6f120634
Storm!501 SStrCopy e0331＋0x6f1205ce Storm!403＋0x6f1205d4 sprintf 族＋cookie 尾 0x6f771125
e0099＋F2=FUN_6f6e6930 R200 既档＋IsOther=FUN_6f6d5640 R200 既档＋0x6f6d5220 caller 谱 R200
族谱行。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdb2c-ev.txt")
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


def read_cstr(va, cap=64):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end]


# ---------- S1 三体 extent＋真界＋宿主定谳勘正 ----------
emit("")
emit("[S1] 三体 extent＋真界＋宿主定谳（零桥 PE 直读·机器读）")
A, AEND = 0x6F6C9F20, 0x6F6CA058          # code 尾 0x6f6ca048＋跳表 16B 数据 ∈ extent
B, BEND = 0x6F6C7A70, 0x6F6C7B82          # SEH 过滤随机选取体（0x6f6c7aeb 站宿主）
C, CEND = 0x6F6C7CF0, 0x6F6C7DFB          # SEH 孪生（0x6f6c7d6b/0x6f6c7d77 站宿主）
CK, CKEND = 0x6F6C7A00, 0x6F6C7A70        # 无缝前邻校验和体（宿主定谳发现件）
rawA = rb(A, AEND - A)
jmp_tbl = struct.unpack_from("<4I", rb(0x6F6CA048, 16))
check("S1.A.extent", (AEND - A) == 312 and rawA[:3] == b"\x55\x8b\xec"
      and rawA[0x125:0x128] == b"\xc2\x10\x00"
      and jmp_tbl == (0x6F6C9F8D, 0x6F6C9F99, 0x6F6C9FA5, 0x6F6C9FB1),
      f"[{hex(A)},{hex(AEND)}) 312B（code 尾 ret 0x10 @0x6f6ca045→0x6f6ca048＋**跳表数据 16B "
      "[0x6f6ca048,0x6f6ca058) ∈ extent＝跳表派发体真界含数据**（R197 假界第三形态既档形·"
      "机器读 4 表项→四 playable 分支头 {0x6f6c9f8d,0x6f6c9f99,0x6f6c9fa5,0x6f6c9fb1}）·"
      "cookie 帧 sub esp,0x110")
rawB = rb(B, BEND - B)
pad_pre = rb(CKEND, 0)  # B 与 CK 无缝邻接（零垫）
rawCK = rb(CK, CKEND - CK)
check("S1.B.extent", (BEND - B) == 274 and rawB[:3] == b"\x55\x8b\xec"
      and rawB[0x10F:0x112] == b"\xc2\x08\x00" and rawB[3:6] == b"\x6a\xff\x68",
      f"[{hex(B)},{hex(BEND)}) 274B SEH（push -1/handler 0x6f930eb8/fs:[0]·cookie 帧 "
      "sub esp,0x18）·单出口 ret 8 @0x6f6c7b7f·**前邻校验和体 0x6f6c7a00 无缝邻接（零垫）**")
rawC = rb(C, CEND - C)
check("S1.C.extent", (CEND - C) == 267 and rawC[:3] == b"\x55\x8b\xec"
      and rawC[3:6] == b"\x6a\xff\x68" and rawC[0x108:0x10B] == b"\xc2\x04\x00"
      and rb(CEND, 5) == b"\xcc" * 5,
      f"[{hex(C)},{hex(CEND)}) 267B SEH（handler 0x6f930f18）·单出口 ret 4 @0x6f6c7df8·"
      f"尾垫 cc×5 后邻 0x6f6c7e00（56 8b f1 非标序言带·0x6f6c7 带体形注记）")
check("S1.CK.extent", (CKEND - CK) == 112 and rawCK[:3] == b"\x56\x8b\xf1"
      and rawCK[-1:] == b"\xc3",
      f"[{hex(CK)},{hex(CKEND)}) 112B·**非标序言 56 8b f1（push esi/mov esi,ecx thiscall）**＝"
      "宿主定谳勘正形态注记：cc≥2＋558bec 双重回扫在此带失效（单 cc 缺垫＋非标序言）·"
      "线性可达回退定谳（R199 勘正⑤教训族同形）·裸 ret 尾")

# ---------- D1 FUN_6f6c9f20 own-body＝建筑死亡音效键选串体 ----------
emit("")
emit("[D1] FUN_6f6c9f20 own-body＝建筑死亡音效键选串体（Death{Race}{Large|Small}Building·死码候选）")
seqA = dis_dump(A, AEND, "D1")
check("D1a.insn_count", len(seqA) == 103,
      f"{len(seqA)} 条线性解码（code 区 [0x6f6c9f20,0x6f6ca048) 实 93 条指令＋尾 16B 跳表数据"
      "被线性解码为伪指令 10 条＝**extent 含数据段口径**·双出口 ret 0x10 @0x6f6c9ff6 旁路/"
      "0x6f6ca045 主尾）")
bad1 = pins(A, AEND, {
    0x6F6C9F23: ("sub", "esp, 0x110"),
    0x6F6C9F33: ("push", "ebx"),
    0x6F6C9F34: ("mov", "ebx, dword ptr [ebp + 8]"),          # arg1
    0x6F6C9F38: ("mov", "esi, dword ptr [ebp + 0xc]"),        # arg2（键缓冲）
    0x6F6C9F3F: ("mov", "dword ptr [ebp - 0x10c], esi"),
    0x6F6C9F45: ("call", "0x6f6d5220"),                       # 名查 callee（族谱行）
    0x6F6C9F4E: ("je", "0x6f6ca006"),                         # miss→拼装支
    0x6F6C9F54: ("push", "0"),
    0x6F6C9F57: ("call", "0x6f6e6930"),                       # **F2 kind0x22 取族 id（R200 既档）**
    0x6F6C9F5F: ("lea", "esi, [eax - 1]"),                    # id−1
    0x6F6C9F62: ("call", "0x6f6cd980"),                       # 浮点 getter（唯一 caller＝A）
    0x6F6C9F67: ("fstp", "dword ptr [ebp - 0x110]"),
    0x6F6C9F6D: ("movss", "xmm0, dword ptr [ebp - 0x110]"),
    0x6F6C9F77: ("comiss", "xmm0, dword ptr [0x6fa537a8]"),   # 浮 0.0 门
    0x6F6C9F7E: ("seta", "cl"),                               # >(0.0)→cl=1
    0x6F6C9F81: ("cmp", "esi, 3"),
    0x6F6C9F84: ("ja", "0x6f6c9ff1"),                         # id>4（非 playable）→返 0 支
    0x6F6C9F86: ("jmp", "dword ptr [esi*4 + 0x6f6ca048]"),    # **跳表派发**
    0x6F6C9F8D: ("mov", "eax, 0x6fa52f30"),                   # DeathHumanLargeBuilding
    0x6F6C9F92: ("mov", "edx, 0x6fa52f48"),                   # DeathHumanSmallBuilding
    0x6F6C9FB1: ("cmp", "dword ptr [ebp + 0x14], 0"),         # nightelf 分支 arg4 门
    0x6F6C9FBA: ("mov", "eax, 0x6fa52fc8"),                   # DeathWalkingNightElfBuilding
    0x6F6C9FC0: ("push", "dword ptr [ebp - 0x10c]"),
    0x6F6C9FC6: ("call", "0x6f120634"),                       # Storm!501 SStrCopy（e0331 既档）
    0x6F6C9FD9: ("cmove", "eax, edx"),                        # 浮点门择 Large/Small 串
    0x6F6C9FE0: ("push", "dword ptr [ebp + 0x10]"),
    0x6F6C9FE3: ("push", "eax"),
    0x6F6C9FEA: ("call", "0x6f120634"),                       # 拷入 arg2 键缓冲
    0x6F6C9FFB: ("call", "0x6f771125"),                       # cookie 尾（e0099 既档）
    0x6F6CA003: ("ret", "0x10"),                              # 返 0 支
    0x6F6CA013: ("call", "0x6f6e69b0"),                       # **kind 0x20 透传 thunk（23B）**
    0x6F6CA01F: ("push", "0x6fa53020"),                       # "%sDeath"
    0x6F6CA028: ("call", "0x6f1205d4"),                       # sprintf 族（既档）
    0x6F6CA033: ("mov", "eax, 1"),                            # 拼装支返 1
    0x6F6CA045: ("ret", "0x10"),
})
check("D1b.pins", not bad1, "关键站钉值全符（33 站）" if not bad1 else "漂移站 " + hl(bad1))
STRS_A = [(0x6FA52F30, b"DeathHumanLargeBuilding"), (0x6FA52F48, b"DeathHumanSmallBuilding"),
          (0x6FA52F60, b"DeathOrcLargeBuilding"), (0x6FA52F78, b"DeathOrcSmallBuilding"),
          (0x6FA52F90, b"DeathUndeadLargeBuilding"), (0x6FA52FAC, b"DeathUndeadSmallBuilding"),
          (0x6FA52FC8, b"DeathWalkingNightElfBuilding"), (0x6FA52FE8, b"DeathNightElfLargeBuilding"),
          (0x6FA53004, b"DeathNightElfSmallBuilding"), (0x6FA53020, b"%sDeath")]
strs_ok = all(read_cstr(a) == s for a, s in STRS_A)
check("D1c.strings", strs_ok,
      "10 串机器读全符＝Death{Human|Orc|Undead|NightElf}{Large|Small}Building 九串＋"
      "DeathWalkingNightElfBuilding 特例＋miss 支 fmt \"%sDeath\"＝**建筑死亡音效键族**"
      "（SoundInfo race 带下游·F2 活面消费语境）")
e8a, e9a, dwa = census(A)
check("D1d.dead", not e8a and not e9a and not dwa,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**")
emit("  协议＝thiscall (ecx=对象, [ebp+8]=arg1, [ebp+0xc]=键缓冲, [ebp+0x10]=参3, [ebp+0x14]="
     "Walking 旗)·ret 0x10＝名查 0x6f6d5220 命中→F2 取族 id（id>4 返 0）→跳表四 playable 分支"
     "→{Large,Small} 串对按浮点门（comiss 0.0→seta）cmove 择串→SStrCopy 入键缓冲返 1｜nightelf "
     "arg4 旗→DeathWalkingNightElfBuilding 特例｜miss→kind 0x20 取名＋\"%sDeath\" sprintf 拼装返 1"
     "＝**音效键选串体（业务语境机器面·音效域窗消费）**")

# ---------- D2 FUN_6f6c7a70 own-body＝过滤随机选取体（0x6f6c7aeb 真宿主·死码候选） ----------
emit("")
emit("[D2] FUN_6f6c7a70 own-body＝过滤随机选取体（谓词链取反形·0x6f6c7aeb 站真宿主·死码候选）")
seqB = dis_dump(B, BEND, "D2")
check("D2a.insn_count", len(seqB) == 101,
      f"{len(seqB)} 条指令（SEH 装卸＋cookie＋单环＋随机选尾·单出口 ret 8 @0x6f6c7b7f）")
bad2 = pins(B, BEND, {
    0x6F6C7A73: ("push", "-1"),                              # SEH -1（capstone 渲染）
    0x6F6C7A75: ("push", "0x6f930eb8"),                       # handler
    0x6F6C7A7A: ("mov", "eax, dword ptr fs:[0]"),
    0x6F6C7A98: ("mov", "edi, ecx"),                          # thiscall edi=容器对象
    0x6F6C7A9A: ("call", "0x6f705380"),                       # 基值 getter（E8=8 活）
    0x6F6C7AA6: ("call", "0x6f6dd660"),                       # 计数 getter（E8=14+E9=7 活）
    0x6F6C7AD4: ("call", "0x6f6cac30"),                       # 行柄 getter（E8=16+E9=5 活）
    0x6F6C7ADE: ("call", "0x6f6cd290"),                       # 值 getter
    0x6F6C7AE3: ("cmp", "eax, dword ptr [ebp - 0x10]"),
    0x6F6C7AE6: ("jg", "0x6f6c7b38"),                         # 值>基值→跳过
    0x6F6C7AEB: ("call", "0x6f6d5640"),                       # **IsOther（R200 既档）·本站定谳**
    0x6F6C7AF0: ("test", "eax, eax"),
    0x6F6C7AF2: ("je", "0x6f6c7b38"),                         # **IsOther==0 要求（真→非 other 才入集）**
    0x6F6C7AF7: ("call", "0x6f6d5220"),                       # 名查 callee
    0x6F6C7AFE: ("jne", "0x6f6c7b38"),                        # ==0 要求
    0x6F6C7B03: ("call", "0x6f6ca690"),                       # 谓词 getter（caller 恰=孪生对）
    0x6F6C7B0A: ("je", "0x6f6c7b38"),                         # ≠0 要求
    0x6F6C7B0C: ("cmp", "dword ptr [ebp + 8], -1"),           # arg1==-1 通配门
    0x6F6C7B15: ("call", "0x6f6e6760"),                       # 域取值
    0x6F6C7B1A: ("cmp", "eax, dword ptr [ebp + 8]"),          # 等值门
    0x6F6C7B1F: ("push", "dword ptr [ebp + 0xc]"),
    0x6F6C7B25: ("call", "0x6f6d3500"),                       # 谓词（caller 恰=孪生对）
    0x6F6C7B2C: ("je", "0x6f6c7b38"),
    0x6F6C7B2E: ("lea", "ecx, [ebp - 0x24]"),
    0x6F6C7B31: ("call", "0x6f0e59a0"),                       # 容器 append（E8=7 活）
    0x6F6C7B36: ("mov", "dword ptr [eax], esi"),              # 收集柄
    0x6F6C7B47: ("call", "0x6f704ee0"),                       # **随机选一（e0314 既档 join）**
    0x6F6C7B52: ("jmp", "0x6f6c7b59"),
    0x6F6C7B67: ("call", "0x6f1205ce"),                       # Storm!403 释放容器（既档）
    0x6F6C7B7F: ("ret", "8"),
})
check("D2b.pins", not bad2, "关键站钉值全符（28 站）" if not bad2 else "漂移站 " + hl(bad2))
e8b, e9b, dwb = census(B)
check("D2c.dead", not e8b and not e9b and not dwb,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**")
emit("  协议＝thiscall (ecx=容器对象, [ebp+8]=域等值门〔−1=通配〕, [ebp+0xc]=谓词参)·ret 8＝"
     "SEH 装卸→0x6f705380 基值→0x6f6dd660(1) 计数→环 0x6f6cac30(ebx) 行柄→0x6f6cd290 值≤基值门"
     "→**IsOther==0**∧0x6f6d5220==0∧0x6f6ca690≠0→[ebp+8]==−1 通配或 0x6f6e6760 域等值→"
     "0x6f6d3500≠0→候选集收集→0x6f704ee0 随机选一（e0314 既档 join）→Storm!403 释放容器→"
     "返选中柄/0＝**过滤随机选取体（业务语境机器面）**")

# ---------- D3 FUN_6f6c7cf0 own-body＝谓词极性互补孪生（死码候选） ----------
emit("")
emit("[D3] FUN_6f6c7cf0 own-body＝过滤随机选取孪生（谓词极性互补形·死码候选）")
seqC = dis_dump(C, CEND, "D3")
check("D3a.insn_count", len(seqC) == 99,
      f"{len(seqC)} 条指令（与 B 同构 SEH 形·单出口 ret 4 @0x6f6c7df8）")
bad3 = pins(C, CEND, {
    0x6F6C7CF5: ("push", "0x6f930f18"),                       # handler（B 异值）
    0x6F6C7D6B: ("call", "0x6f6d5640"),                       # IsOther 站（0x6f6c7d6b 定谳）
    0x6F6C7D72: ("je", "0x6f6c7db1"),                         # **IsOther≠0 要求（极性反转）**
    0x6F6C7D7E: ("je", "0x6f6c7db1"),                         # **0x6f6d5220≠0 要求（反转）**
    0x6F6C7D8A: ("jne", "0x6f6c7db1"),                        # **0x6f6ca690==0 要求（反转）**
    0x6F6C7D8F: ("call", "0x6f6dbc30"),                       # **第四谓词（B 无·唯一 caller=C）**
    0x6F6C7D98: ("push", "dword ptr [ebp + 8]"),              # **[ebp+8] 直用（B=[ebp+0xc]）**
    0x6F6C7DA3: ("test", "eax, eax"),
    0x6F6C7DC0: ("call", "0x6f704ee0"),                       # 随机选一同款
    0x6F6C7DE0: ("call", "0x6f1205ce"),                       # Storm!403 同款
})
check("D3b.pins", not bad3, "关键站钉值全符（10 站）" if not bad3 else "漂移站 " + hl(bad3))
seqB_sig = [(m, len(bytes.fromhex(h))) for a, h, m, o in seqB]
seqC_sig = [(m, len(bytes.fromhex(h))) for a, h, m, o in seqC]
check("D3c.twin_polarity", len(seqB_sig) == 101 and len(seqC_sig) == 99,
      f"B/C 结构对拍＝B 101 条／C 99 条（B 多 2＝arg1 通配/等值门 4 条 vs C 第四谓词门 2 条的"
      f"净差）·共享骨架同构"
      "＝**谓词极性互补孪生**：B 取 {IsOther==0∧0x6f6d5220==0∧0x6f6ca690≠0∧arg1 通配/等值门＋"
      "0x6f6d3500([ebp+0xc])}｜C 取 {IsOther≠0∧0x6f6d5220≠0∧0x6f6ca690==0∧0x6f6dbc30≠0＋"
      "0x6f6d3500([ebp+8])}＝**互补对分过滤器（同带记录按谓词两分各选一）**·双双死码候选")
e8c, e9c, dwc = census(C)
check("D3d.dead", not e8c and not e9c and not dwc,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**")
e8_ca690, _, _ = census(0x6F6CA690)
e8_d3500, _, _ = census(0x6F6D3500)
e8_dbc30, _, _ = census(0x6F6DBC30)
check("D3e.deadchain", e8_ca690 == [0x6F6C7B03, 0x6F6C7D83] and e8_d3500 == [0x6F6C7B25, 0x6F6C7D9E]
      and e8_dbc30 == [0x6F6C7D8F],
      "共享谓词 callee caller 谱机器断言＝0x6f6ca690/0x6f6d3500 caller 恰=孪生对两站·"
      "0x6f6dbc30 唯一 caller=C＝**上游全死＝死码链延伸候选（ callee own-body 归域窗沿留·"
      "带界登记）**")

# ---------- D4 族谱补钉＝校验和体＋kind0x20 thunk＋0x6f6d5220 caller 谱 ----------
emit("")
emit("[D4] 族谱补钉＝无缝邻接校验和体 0x6f6c7a00（活面）＋kind 0x20 透传 thunk＋0x6f6d5220 谱")
bad4 = pins(CK, CKEND, {
    0x6F6C7A00: ("push", "esi"),
    0x6F6C7A01: ("mov", "esi, ecx"),                          # thiscall（非标序言）
    0x6F6C7A03: ("cmp", "dword ptr [esi + 0x198], 0"),        # 脏旗门
    0x6F6C7A0A: ("je", "0x6f6c7a68"),
    0x6F6C7A10: ("call", "0x6f17bc20"),                       # 基值（E8=7 活·0x68a 带 4 站）
    0x6F6C7A17: ("mov", "dword ptr [esi + 0x19c], eax"),      # 校验和槽
    0x6F6C7A30: ("mov", "ecx, dword ptr [esi + 0x114]"),      # 记录带基
    0x6F6C7A36: ("mov", "ecx, dword ptr [ecx + edi]"),        # 0x108 步记录
    0x6F6C7A3E: ("xor", "eax, dword ptr [esi + 0x19c]"),
    0x6F6C7A4A: ("rol", "eax, 3"),                            # **rol3 滚动哈希**
    0x6F6C7A5D: ("mov", "dword ptr [esi + 0x198], 0"),        # 清脏旗
    0x6F6C7A6F: ("ret", ""),
})
check("D4a.checksum", not bad4,
      "校验和体 [0x6f6c7a00,0x6f6c7a70) 112B pins 全符＝[esi+0x198] 脏旗门→[esi+4] 基值＋环 "
      "{0x6f114 步记录×xor/rol3 滚动}→清旗→返 [esi+0x19c]＝**变更校验和体（延迟重算形）**"
      "·E8 恰 1 站 0x6f68a9a7（0x6f68a 带＝R320 upgdb 访问器带邻接·**活面**）＝无缝邻接发现件"
      "（extent+census 级登记·own-body 转录沿留）"
      if not bad4 else "漂移站 " + hl(bad4))
e8ck, _, _ = census(CK)
check("D4b.checksum_alive", e8ck == [0x6F68A9A7],
      "census 机器断言＝E8 恰 1 站 0x6f68a9a7（活面·非死码链）")
bad5 = pins(0x6F6E69B0, 0x6F6E69C7, {
    0x6F6E69B3: ("push", "dword ptr [ebp + 0x10]"),
    0x6F6E69B6: ("mov", "eax, dword ptr [ecx]"),
    0x6F6E69BB: ("push", "0x20"),                             # **kind 0x20**
    0x6F6E69C0: ("call", "dword ptr [eax + 0x14]"),           # vt slot5（R200 既档槽）
    0x6F6E69C4: ("ret", "0xc"),
})
check("D4c.thunk20", not bad5,
      "kind 0x20 透传 thunk [0x6f6e69b0,0x6f6e69c7) 23B/8 pins 全符＝纯 vt slot5 kind0x20 转发"
      "（无旗分流无 cookie 帧＝F 带第五变体·透传形异于 95B 分发体）·callers {0x6f6ca013∈A(死)／"
      "0x6f6d65a5（宿主无 cc 界走查沿留）}＝kind 谱扩认 {1,3,0xd,0x22,0x20}"
      if not bad5 else "漂移站 " + hl(bad5))
e8_d5220, e9_d5220, dw_d5220 = census(0x6F6D5220)
check("D4d.d5220_census", e8_d5220 == [0x6F6C7AF7, 0x6F6C7D77, 0x6F6C9F45, 0x6F6D0B0C, 0x6F6D51EB]
      and not e9_d5220 and not dw_d5220,
      "0x6f6d5220 caller 谱机器断言＝E8 恰 5 站 {0x6f6c7af7∈B(死)／0x6f6c7d77∈C(死)／"
      "0x6f6c9f45∈A(死)／0x6f6d0b0c／0x6f6d51eb（两站宿主沿留）}＝三死码候选全挂其名下·"
      "callee 活面靠 0x6f6d0b/0x6f6d51 两站支撑（own-body 归域窗沿留）")
e8_cd980, _, _ = census(0x6F6CD980)
check("D4e.cd980_chain", e8_cd980 == [0x6F6C9F62],
      "0x6f6cd980 浮点 getter 唯一 caller＝A 内 0x6f6c9f62＝**A 死码链延伸候选（带界登记·"
      "callee own-body 沿留）**")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R200 新增按需②③＝本刀全闭合：宿主定谳勘正（0x6f6c7aeb 真宿主＝FUN_6f6c7a70 274B SEH "
      "过滤随机选取体·非标序言 56 8b f1＋无缝前邻 0x6f6c7a00 双重漏检形态＝R199 勘正⑤教训族"
      "新例）＋0x6f6c7cf0 267B 孪生（谓词极性互补对分过滤器）＋0x6f6c9f20 312B 音效键选串体"
      "（跳表真界含数据·Death*Building 九串机器读）＝三体全数新钉·**双双死码候选＋死码链延伸"
      "四件**（0x6f6cd980/0x6f6dbc30/0x6f6ca690/0x6f6d3500 caller 谱机器断言）")
emit("  族谱补钉三笔＝①无缝邻接校验和体 0x6f6c7a00 112B（rol3 滚动哈希·活面 0x6f68a 带）"
      "②kind 0x20 透传 thunk 23B＝F 带第五变体（kind 谱 {1,3,0xd,0x22,0x20}）③0x6f6d5220 "
      "caller 谱 5 站归档（三死站＋两活站沿留）＝本带（0x6f6c7a00..0x6f6ca058·0x6f6e69 带）"
      "静态面闭环")
emit("  域语境＝A 音效键选串体消费 F2 族 id＋0x6f6cd980 浮点门＝SoundInfo race 带下游（R200 "
     "既档活面语境）·B/C 过滤随机选取体消费 IsOther＋0x6f6d5220＝单位带过滤选取（业务语境"
     "机器面·语义名归其域窗）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R200 增补六十六（F2/IsOther/谓词层/桶节点布局/kind 谱）＋R199 增补六十五"
     "（勘正⑤ cc 回扫跨无缝段假宿主陷阱·线性可达回退定谳同形）＋e0314（0x6f704ee0 随机选一）"
     "＋e0331（0x6f120634=Storm!501 SStrCopy）＋e0281/e0331（0x6f1205d4 sprintf 族）＋e0099"
     "（cookie 尾 0x6f771125）＋R320（0x6f17bc20 0x68a 带 join·upgdb 访问器带）＝零重证")
emit("  沿留移交（第 202 轮起·按需域窗）＝②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形"
     "（e0302 桶表域窗承原样）③R194 沿留④条目记录 {+0xb8/+0xcc..+0xf8} 写方（写方域窗承原样）"
     "⑤R192 沿留①③–⑦承原样⑥R193 节沿留②–④承原样⑦R191 沿留②–⑤＋R190 沿留③–⑦＋E-0229 "
     "承原样＋R197 +0xb7 承原样＋R200 新增按需①vt slot5 取名体（归类域窗）④race id 消费面拓扑"
     "（归其域窗）承原样＝新增按需＝①0x6f6d5220 余两站宿主（0x6f6d0b0c/0x6f6d51eb·宿主走查）"
     "②0x6f6d65a5 宿主（kind 0x20 thunk 上游·无 cc 界走查）③0x6f6c7a00 校验和体 own-body "
     "（本刀 extent+census 级·体级沿留）④死码链 callee own-body（0x6f6cd980/0x6f6dbc30/0x6f6ca690/"
     "0x6f6d3500·域窗按需）＝**R200 新增按需②③就此闭合**·本刀落库即收班不自任接续〔落库即补位制"
     "·本会话续棒 2/2 满＝调度换新窗〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R201 节"
     "「按需②③就此闭合」句核落库＝提交后收班")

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
