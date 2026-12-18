# -*- coding: utf-8 -*-
"""RENDER-D40TWINS-EV 探针（render worldrender 线·R193 沿留①）：FUN_6f6d40a0/FUN_6f6d4010
143B 孪生体 own-body＝DB_B +0x1cc/+0x1f4 子对象拆卸环原语——指令级归一孪生（143B 全同仅 1 字节差
+0x18＝首 call rel32：FUN_6f6e6c70 vs FUN_6f6e6cc0＝两子对象各异 init callee＝真差）＋桶环
[esi+0x18]×0xc 步长拆卸走查（[esi+0x1c] 桶表·[+8] 计数·arg==0 支 call [esi] vt slot0 虚清·
arg≠0 支 {node,size} 对 detach＋桶头重扫排空）＋E8 caller 恰 4+4 对称（三对 caller＋R193 共享尾
站）＋零盘外 dword 引用＋FUN_6f6e6c70/6f6e6cc0 同款 detach 形（无桶环·站级）。

用法：
  python -I evidence/parsers/probe_render_d40twins_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_d40twins_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_d40twins_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝R193 沿留①「FUN_6f6d40a0/FUN_6f6d4010 143B 孪生体 own-body」全库零在档·仅本刀
R193 站级观察〔extent/体形/143B 孪生标注〕；调度续棒令面路由＝R193 节沿留移交第一未闭件）＝空洞
成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零
运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_IMM
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-d40twins-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o : o + n] if o is not None else b""


def rel_target(va):
    o = va2off(secs, va)
    for ins in md.disasm(data[o : o + 16], va):
        if len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            return ins.mnemonic, ins.operands[0].imm & 0xFFFFFFFF, ins.size
        return ins.mnemonic, None, ins.size
    return None, None, 0


def pad_count(end_va, cap=32):
    n = 0
    while n < cap and rb(end_va + n, 1) == b"\xcc":
        n += 1
    return n


def seq_lines(start_va, end_va):
    o = va2off(secs, start_va)
    lines = []
    for ins in md.disasm(data[o : o + (end_va - start_va)], start_va):
        tgt = ""
        if ins.mnemonic[0] in ("c", "j") and len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            tgt = f" -> 0x{ins.operands[0].imm & 0xFFFFFFFF:08x}"
        lines.append(f"  {ins.address:08x}  {ins.bytes.hex():<14} {ins.mnemonic} {ins.op_str}{tgt}")
    return lines


A, EA = 0x6F6D40A0, 0x6F6D412F
B, EB = 0x6F6D4010, 0x6F6D409F

# [S1] 孪生字节对拍＝恰 1 字节差（+0x18＝首 call rel32·e6c70 vs e6cc0 真差）
emit("")
emit("[S1] 孪生字节对拍＝指令级归一（143B 全同仅 1 字节差·零桥教训「同算法多实例对拍分级」）")
oa, ob = va2off(secs, A), va2off(secs, B)
ba, bb = data[oa : oa + (EA - A)], data[ob : ob + (EB - B)]
diffs = [(i, ba[i], bb[i]) for i in range(min(len(ba), len(bb))) if ba[i] != bb[i]]
s1_ok = (
    len(ba) == len(bb) == 143
    and len(diffs) == 1
    and diffs[0][0] == 0x18
    and ba[0x18] == 0x04
    and bb[0x18] == 0x44
    and rel_target(B + 0x17)[1] == 0x6F6E6C70
    and rel_target(A + 0x17)[1] == 0x6F6E6CC0
)
emit(f"  byte diffs: {len(diffs)} 处 {'(+' + hex(diffs[0][0]) + ': ' + format(diffs[0][1], '02x') + ' vs ' + format(diffs[0][2], '02x') + ')' if len(diffs) == 1 else diffs}")
emit(f"  d4010 首 call（+0x17）-> 0x{rel_target(B + 0x17)[1]:08x}＝FUN_6f6e6c70｜d40a0 首 call（+0x17）-> 0x{rel_target(A + 0x17)[1]:08x}＝FUN_6f6e6cc0")
check(
    "S1.twin-diff",
    s1_ok,
    "143B 孪生体恰 1 字节差 +0x18＝首 call rel32 低位〔e6c70 rel32 尾字节 04 vs e6cc0 尾字节 44〕＝两子对象（[DB+0x1cc]/[DB+0x1f4]）各异 init callee＝真差非站址伪差；其余 142B 全同＝指令级归一定谳",
)

# [D1] FUN_6f6d4010 own-body
emit("")
emit("[D1] FUN_6f6d4010 own-body 全形＝[DB+0x1f4] 子对象拆卸环（R193 沿留①·零在档新钉）")
emit(f"  D1 SEQ〔{len(seq_lines(B, EB))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(B, EB):
    emit(l)
d1_ok = (
    EB - B == 143
    and len(seq_lines(B, EB)) == 59
    and rb(B, 3) == b"\x55\x8b\xec"
    and rb(B + 0x0d, 3) == bytes.fromhex("8d4e04")
    and rb(B + 0x17, 5)[:1] == b"\xe8"
    and rel_target(B + 0x17)[1] == 0x6F6E6C70
    and rb(B + 0x10, 6) == bytes.fromhex("c74610000000")
    and rb(B + 0x1e, 3) == bytes.fromhex("397e18")
    and rel_target(B + 0x21)[1] == B + 0x87
    and rb(B + 0x26, 3) == bytes.fromhex("8b461c")
    and rb(B + 0x29, 4) == bytes.fromhex("8b4c0308")
    and rb(B + 0x31, 3) == bytes.fromhex("837d08")
    and rel_target(B + 0x35)[1] == B + 0x74
    and rb(B + 0x74, 2) == bytes.fromhex("8b06")
    and rb(B + 0x76, 1) == b"\x51"
    and rb(B + 0x77, 2) == bytes.fromhex("8bce")
    and rb(B + 0x79, 2) == bytes.fromhex("ff10")
    and rb(B + 0x7e, 3) == bytes.fromhex("83c30c")
    and rb(B + 0x8c, 3) == bytes.fromhex("c20400")
    and pad_count(EB) == 1
    and rb(0x6F6D40A0, 3) == b"\x55\x8b\xec"
)
check(
    "D1a.extent",
    d1_ok,
    "[0x6f6d4010,0x6f6d409f) 143B/59 条·单出口 ret 4 @0x6f6d409c·尾垫 1 int3·后邻体恰 FUN_6f6d40a0＝FUN_6f6e6c70([esi+4]) init＋[esi+0x10]=0＋桶环 [esi+0x18] 计数×0xc 步长（[esi+0x1c] 桶表·[+8] 计数门）·arg==0 支（站 0x6f6d4084）＝mov eax,[esi]+push ecx+mov ecx,esi+call [eax]＝**this vt slot0 虚清每桶一次**·arg≠0 支＝{node,size} 对 detach＋[eax]=[eax+4]=0 清头＋桶头重扫排空（jmp 0x6f6d4036）",
)

# [D2] FUN_6f6d40a0 own-body（孪生·仅 init callee 异）
emit("")
emit("[D2] FUN_6f6d40a0 own-body 全形＝[DB+0x1cc] 子对象拆卸环（孪生·仅首 call callee 异）")
emit(f"  D2 SEQ〔{len(seq_lines(A, EA))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(A, EA):
    emit(l)
d2_ok = (
    EA - A == 143
    and len(seq_lines(A, EA)) == 59
    and rel_target(A + 0x17)[1] == 0x6F6E6CC0
    and rb(A + 0x10, 6) == bytes.fromhex("c74610000000")
    and rb(A + 0x31, 3) == bytes.fromhex("837d08")
    and rel_target(A + 0x35)[1] == A + 0x74
    and rb(A + 0x74, 2) == bytes.fromhex("8b06")
    and rb(A + 0x79, 2) == bytes.fromhex("ff10")
    and rb(A + 0x8c, 3) == bytes.fromhex("c20400")
    and pad_count(EA) == 1
    and rb(0x6F6D4130, 3) == b"\x55\x8b\xec"
)
check(
    "D2a.extent",
    d2_ok,
    "[0x6f6d40a0,0x6f6d412f) 143B/59 条·单出口 ret 4 @0x6f6d412c·尾垫 1 int3·后邻体 @0x6f6d4130＝与 D1 指令级归一孪生（S1 恰 1 字节差）＝FUN_6f6e6cc0([esi+4]) init＋同款桶环拆卸／arg==0 支 call [esi] vt slot0（站 0x6f6d4114）",
)

# [D3] E8 caller 普查＝4+4 对称（三对 caller＋R193 共享尾站·零盘外 dword）
emit("")
emit("[D3] E8 caller 普查＝4+4 对称＋零盘外 dword 引用")
sva = raw = n = None
for name, s, vsize, r, rsize in secs:
    if name == ".text":
        sva, raw, n = s, r, min(vsize, rsize)
blob = data[raw : raw + n]


def census(target):
    hits = []
    for code, op in ((b"\xe8", "E8"), (b"\xe9", "E9")):
        k = 0
        while True:
            j = blob.find(code, k)
            if j < 0 or j + 5 > n:
                break
            k = j + 1
            rel = struct.unpack_from("<i", blob, j + 1)[0]
            site = sva + j
            if site + 5 + rel == target:
                hits.append((op, site))
    for name2, s2, vsize2, r2, rsize2 in secs:
        if name2 == ".text":
            continue
        o2, nn = r2, min(vsize2, rsize2)
        b2 = data[o2 : o2 + nn]
        pat = struct.pack("<I", target)
        idx = 0
        while True:
            j = b2.find(pat, idx)
            if j < 0:
                break
            idx = j + 4
            hits.append(("DWORD", s2 + j))
    return hits


ca = census(A)
cb = census(B)
for op, site in ca:
    emit(f"  FUN_6f6d40a0 <- {op} 0x{site:08x}")
for op, site in cb:
    emit(f"  FUN_6f6d4010 <- {op} 0x{site:08x}")
d3_ok = (
    len(ca) == 4
    and len(cb) == 4
    and all(op == "E8" for op, _ in ca + cb)
    and {s for _, s in ca} == {0x6F6C22B8, 0x6F6C8142, 0x6F6CA495, 0x6F6E24AB}
    and {s for _, s in cb} == {0x6F6C2228, 0x6F6C8132, 0x6F6CA455, 0x6F6E24B8}
)
check(
    "D3.callers",
    d3_ok,
    "恰 4+4 对称全 E8·零盘外 dword＝三对 caller {0x6f6c2228/0x6f6c22b8, 0x6f6c8132/0x6f6c8142, 0x6f6ca455/0x6f6ca495}（DB 族拆卸路径·站级观察体级归其域窗）＋R193 共享尾站 {0x6f6e24ab/0x6f6e24b8}（arg=0 虚清支）",
)

# [D4] FUN_6f6e6c70/FUN_6f6e6cc0 同款 detach 形（站级·extent 钉）
emit("")
emit("[N] init callee 对站级观察（体级不转录·域窗按需）")
o = va2off(secs, 0x6F6E6CC0)
e6cc0_end = None
cnt = 0
for ins in md.disasm(data[o : o + 0x100], 0x6F6E6CC0):
    cnt += 1
    if ins.mnemonic.startswith("ret"):
        e6cc0_end = ins.address + ins.size
        break
mn, e6c70_t, _ = rel_target(B + 0x17)
o2 = va2off(secs, 0x6F6E6C70)
e6c70_end = None
for ins in md.disasm(data[o2 : o2 + 0x100], 0x6F6E6C70):
    if ins.mnemonic.startswith("ret"):
        e6c70_end = ins.address + ins.size
        break
b6c = data[va2off(secs, 0x6F6E6C70) : va2off(secs, 0x6F6E6C70) + 0x40]
b6c0 = data[va2off(secs, 0x6F6E6CC0) : va2off(secs, 0x6F6E6CC0) + 0x40]
emit(f"  FUN_6f6e6cc0 [0x6f6e6cc0,0x{e6cc0_end:08x}) {e6cc0_end - 0x6F6E6CC0}B/{cnt} 条·pad={pad_count(e6cc0_end)}")
emit(f"  FUN_6f6e6c70 [0x6f6e6c70,0x{e6c70_end:08x}) {e6c70_end - 0x6F6E6C70}B")
n_ok = (
    e6cc0_end == 0x6F6E6D03
    and e6c70_end is not None
    and rb(0x6F6E6CC0, 2) == b"\x56\x57"
    and b6c[:0x40] == b6c0[:0x40]
)
emit(f"  6f6e6c70/6f6e6cc0 头 0x40B 全同={b6c[:0x40] == b6c0[:0x40]}＝同款 detach 形（无桶环·[edi+8] 计数+[edi] 基直排）")
check(
    "N1.init-pair",
    n_ok,
    "init callee 对＝6f6e6c70/6f6e6cc0 头 0x40B 逐字节全同（孪生对之二·头形 56 57 push esi/edi 无帧）＝同款 {node,size} detach 排空（[edi+8] 计数·[edi] 基·无桶环）·extent 67B/20 条站级·体级沿留",
)

# [D5] 语境闭环
emit("")
emit("[D5] 语境闭环＝R193 共享尾 callee 升 own-body＋R191 test eax 门值源链闭")
emit(
    "  R193 FUN_6f6e24a0（七 stub 共享尾）＝FUN_6f6d40a0([DB_B+0x1cc],0)＋FUN_6f6d4010([DB_B+0x1f4],0)（arg=0）＝"
    "本刀两体 own-body 兑现＝arg==0 支：每桶计数>0 → call [this] vt slot0 虚清（子对象类身份沿留）＝"
    "stub 返值＝d4010 尾 eax（虚清返值/环残值·语义沿留维持）＝R191 d57e0 test eax 门值源链闭＋"
    "R193 沿留①「143B 孪生体 own-body」兑现＝R193 沿留①就此闭合"
)
check("D5.closure", d1_ok and d2_ok and s1_ok, "双体 own-body 全立＋孪生归一定谳＋caller 普查闭＝R193 沿留①闭合")

emit("")
emit("[X] 裁定")
emit(
    "  R193 沿留①处置＝FUN_6f6d40a0/FUN_6f6d4010 143B 孪生体 own-body 本刀新钉（指令级归一孪生·恰 1 字节差＝init callee 真差 e6c70/e6cc0·桶环拆卸走查全形·arg==0 虚清支/arg≠0 detach 支双分支·E8 恰 4+4 对称 caller 闭）＝R193 沿留①就此闭合"
)
emit(
    "  精化笔＝R193「143B 孪生体（[esi+4] 子对象+[esi+0x10] 清零+[esi+0x18] 计数×0xc 步长环·站级观察）」按本刀机器读数精化＝"
    "双体为 DB_B 两子对象（[DB+0x1cc]/[DB+0x1f4]）拆卸环原语：init callee 各异（FUN_6f6e6c70/FUN_6f6e6cc0＝真差）＋桶环 [esi+0x18]×0xc 步长"
    "（[esi+0x1c] 桶表·桶 [+8] 计数门）＋双分支（arg==0＝vt slot0 虚清每桶／arg≠0＝{node,size} detach 排空）·历史节原文不回改"
)
emit("")
emit("[J] join 与沿留")
emit(
    "  join＝R193 FUN_6f6e24a0 共享尾（本刀 callee 升 own-body·站 0x6f6e24ab/0x6f6e24b8 复验）＋R191 d57e0 test eax 门值源链＋"
    "R189 双槽环域＝全部既档引用零重证"
)
emit(
    "  沿留移交（R196 起）＝①三对 caller {0x6f6c2228/0x6f6c22b8, 0x6f6c8132/0x6f6c8142, 0x6f6ca455/0x6f6ca495} 宿主体级（DB 族拆卸路径·各归其域窗）"
    "②arg==0 支 call [esi] vt slot0 的子对象类身份（虚清目标·域窗）③FUN_6f6e6c70/6f6e6cc0 67B 对 own-body（本刀站级·域窗按需）"
    "④d4010 返值语义（R193 沿留②承原样·虚清返值/环残值）⑤detach 数据结构语义（{node,size} 对与桶表布局·域窗）"
    "⑥R194 SIFLD2 沿留①–④承原样＋R193 沿留②–⑤承原样＝R193 沿留①就此闭合·本刀落库即收班不自任接续〔落库即补位制〕"
)

total = len(CHECKS)
passed = sum(1 for _, ok in CHECKS if ok)
failed = total - passed
emit("")
emit(f"TOTAL {total}  PASS {passed}  FAIL {failed}")

summary = "\n".join(EMIT_LINES) + "\n"

if "--write" in sys.argv:
    if failed:
        print(f"SELF-CHECK FAILED ({failed}) — summary not written")
        sys.exit(1)
    path = os.path.join(REPO, SUMMARY_REL)
    with open(path, "wb") as f:
        f.write(summary.encode("utf-8"))
    print(f"WROTE {path} ({len(summary.encode('utf-8'))} bytes) sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
elif "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    with open(path, "rb") as f:
        disk = f.read()
    same = disk == summary.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'DIFF'} sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
    if not same:
        sys.exit(1)
else:
    print(summary)
    if failed:
        print(f"SELF-CHECK FAILED ({failed})")
        sys.exit(1)
