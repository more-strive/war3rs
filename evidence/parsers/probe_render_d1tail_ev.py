# -*- coding: utf-8 -*-
"""RENDER-D1TAIL-EV 探针（render worldrender 线·R190 沿留①）：D1 尾查三 callee＋换算体＋slot3
虚调包装体 own-body＝缺省变体取值链纵深——FUN_6f6cc370 记录带选择子解析（三出口·be80 门+0x108
步长记录带扫描）＋FUN_6f6ce7d0 字段 HDBFIELD get-or-create（cda40 目标库选择+WESTRING_WARNING_
UNKNOWNDBFIELD 惰建+Ordinal_578 组合名+bdf0 既档 join）＋FUN_6f6ce8c0 变体拼名行定位+float 读
（caa50+bf30+c85e0 零分支单路径）＋FUN_6f6d0200 自定义记录 float 读（d0090 查址+vt slot2 类型门
+0x410 缺省/0x10 值支+未中 cdd90 父库递归）＋FUN_6f6d57e0 槽对象 vt slot3 域判包装（d5740 在库查
薄链直穿）。

用法：
  python -I evidence/parsers/probe_render_d1tail_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_d1tail_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_d1tail_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝五体 own-body 全库零在档：FUN_6f6cc370/FUN_6f6ce8c0/FUN_6f6d0200/FUN_6f6d57e0＝
零既档（仅 R190/R189/e0340 站级）；FUN_6f6ce7d0＝e0229e raw 载 Ghidra 伪码（体级既档 join·伪码
漏 edx 参与漏 ecx 键名字面·本刀机器读数精化）＋e0229:180 bdf0 callers 21 站含 0x6f6ce7d0＋
e0229:179 文字引 raw d#0＝引号错位勘正笔）＝空洞成立。零 REA job〔零桥 capstone PE 直读〕、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；
只读盘面 Game.dll。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-d1tail-ev.txt")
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


def rel_targets(va):
    """解码 va 处一条指令；若为 call/jmp imm 则返回目标地址。"""
    o = va2off(secs, va)
    for ins in md.disasm(data[o : o + 16], va):
        if len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            return ins.mnemonic, ins.operands[0].imm & 0xFFFFFFFF, ins.size
        return ins.mnemonic, None, ins.size
    return None, None, 0


def walk_extent(start_va, window=0x400):
    """越块续体感知 extent walk：ret 真界＝无任何更晚分支目标 >= ret 终址。"""
    o = va2off(secs, start_va)
    blob = data[o : o + window]
    branches = []
    rets = []
    end = None
    for ins in md.disasm(blob, start_va):
        if ins.mnemonic.startswith("ret"):
            rets.append((ins.address, ins.size, ins.address + ins.size))
            crossed = any(t >= r_end for _, t, _b in branches for r_end in [ins.address + ins.size])
            if not crossed:
                end = ins.address + ins.size
                break
        elif ins.mnemonic[0] == "j" and len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            branches.append((ins.address, ins.operands[0].imm & 0xFFFFFFFF, ins.address + ins.size))
    return end, rets, branches


def seq_lines(start_va, end_va):
    o = va2off(secs, start_va)
    lines = []
    for ins in md.disasm(data[o : o + (end_va - start_va)], start_va):
        tgt = ""
        if ins.mnemonic[0] in ("c", "j") and len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            tgt = f" -> 0x{ins.operands[0].imm & 0xFFFFFFFF:08x}"
        lines.append(f"  {ins.address:08x}  {ins.bytes.hex():<14} {ins.mnemonic} {ins.op_str}{tgt}")
    return lines


def cstr_at(va, cap=64):
    b = rb(va, cap)
    z = b.find(b"\x00")
    return b[: z if z >= 0 else cap]


def pad_count(end_va, cap=32):
    n = 0
    while n < cap and rb(end_va + n, 1) == b"\xcc":
        n += 1
    return n


# [S1] R190/R189 caller 站谱机械复验（E8 rel32 五站）
CALLER_STATIONS = [
    (0x6F6CEB54, 0x6F6CC370, "FUN_6f6ceb40→FUN_6f6cc370（R190 D1 SEQ 站 0x6f6ceb54）"),
    (0x6F6CEB6D, 0x6F6CE7D0, "FUN_6f6ceb40→FUN_6f6ce7d0（R190 D1 SEQ 站 0x6f6ceb6d）"),
    (0x6F6CEB7B, 0x6F6CE8C0, "FUN_6f6ceb40→FUN_6f6ce8c0（R190 D1 SEQ 站 0x6f6ceb7b）"),
    (0x6F6CDC4E, 0x6F6D0200, "FUN_6f6cdc00→FUN_6f6d0200（R190 D4 SEQ 站 0x6f6cdc4e）"),
    (0x6F6CD4A9, 0x6F6D57E0, "FUN_6f6cd480→FUN_6f6d57e0（R190 D3 SEQ 站 0x6f6cd4a9）"),
]
emit("")
emit("[S1] caller 站谱机械复验（R190 SEQ 既钉五站·E8 rel32 目标对拍）")
ok = True
det = []
for st, tgt, label in CALLER_STATIONS:
    raw = rb(st, 5)
    mn, got, sz = rel_targets(st)
    good = raw[0] == 0xE8 and got == tgt and sz == 5
    ok = ok and good
    det.append(f"0x{st:08x}->0x{got:08x}{'✓' if good else '✗'}")
    emit(f"  0x{st:08x}  {raw.hex(' ')}  {label}")
check("S1.caller-stations", ok, " ".join(det))

# [D0] FUN_6f17be80 门体头形（站级 join·非 own-body 转录）
emit("")
emit("[D0] FUN_6f17be80 门体头形＝名存在门 0/1（e0229:180 bdf0 族同源·站级 join）")
d0_end, _, _ = walk_extent(0x6F17BE80)
emit(f"  D0 SEQ〔{len(seq_lines(0x6F17BE80, d0_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F17BE80, d0_end):
    emit(l)
d0_ok = (
    d0_end == 0x6F17BE90
    and rb(0x6F17BE80, 1) == b"\x52"
    and rb(0x6F17BE81, 3) == bytes.fromhex("83c110")
    and rel_targets(0x6F17BE84)[1] == 0x6F17D6B0
    and rb(0x6F17BE89, 6) == bytes.fromhex("f7d81bc0f7d8")
    and rb(0x6F17BE8F, 1) == b"\xc3"
)
check(
    "D0.gateform",
    d0_ok,
    "[0x6f17be80,0x6f17be90) 16B＝push edx+add ecx,0x10+call FUN_6f17d6b0（e0229 查空哈希 join·哈希表在 [ecx+0x10]）+neg/sbb/neg {0,1} 归一+ret",
)

# [D1] FUN_6f6cc370 own-body＝记录带选择子解析
emit("")
emit("[D1] FUN_6f6cc370 own-body 全形＝记录带选择子解析（R190 沿留①·零既档新钉）")
d1_end, d1_rets, _ = walk_extent(0x6F6CC370)
emit(f"  D1 SEQ〔{len(seq_lines(0x6F6CC370, d1_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6CC370, d1_end):
    emit(l)
d1_extent_ok = (
    d1_end == 0x6F6CC3D8
    and [r[0] for r in d1_rets] == [0x6F6CC389, 0x6F6CC3CB, 0x6F6CC3D5]
    and all(r[2] - r[0] == 3 for r in d1_rets)
    and pad_count(d1_end) == 8
    and rb(0x6F6CC3E0, 3) == b"\x55\x8b\xec"
)
check(
    "D1a.extent",
    d1_extent_ok,
    "[0x6f6cc370,0x6f6cc3d8) 104B·三出口 ret 4 {0x6f6cc389/0x6f6cc3cb/0x6f6cc3d5}·越块续体形（je 0x6f6cc383 目标=首 ret 终址 0x6f6cc38c 续体）·尾垫 8 int3·后邻体 @0x6f6cc3e0",
)
d1_pins_ok = (
    rb(0x6F6CC379, 3) == bytes.fromhex("8b4b04")
    and rel_targets(0x6F6CC37C)[1] == 0x6F17BE80
    and rb(0x6F6CC385, 2) == bytes.fromhex("33c0")
    and rel_targets(0x6F6CC383)[1] == 0x6F6CC38C
    and rb(0x6F6CC390, 6) == bytes.fromhex("39b310010000")
    and rel_targets(0x6F6CC396)[1] == 0x6F6CC3C4
    and rb(0x6F6CC3A0, 6) == bytes.fromhex("8b8b14010000")
    and rb(0x6F6CC3B6, 6) == bytes.fromhex("81c708010000")
    and rel_targets(0x6F6CC3AC)[1] == 0x6F17BE80
    and rel_targets(0x6F6CC3B3)[1] == 0x6F6CC3CE
    and rb(0x6F6CC3CF, 3) == bytes.fromhex("8d4601")
    and rb(0x6F6CC3C6, 3) == bytes.fromhex("83c8ff")
)
check(
    "D1b.pins",
    d1_pins_ok,
    "be80([ebx+4],X) 门（站 0x6f6cc37c）→命中 xor eax,eax ret 4 返 0｜未中→[ebx+0x110] 计数/[ebx+0x114] 数组 0x108 步长逐记录（首 dword=字段表对象）be80(rec,X)（站 0x6f6cc3ac）首命中→lea eax,[esi+1] ret 4｜环尽 or eax,-1 ret 4",
)

# [D2] FUN_6f6ce7d0 own-body＝字段 HDBFIELD get-or-create
emit("")
emit("[D2] FUN_6f6ce7d0 own-body 全形＝字段 HDBFIELD get-or-create（R190 沿留①·e0229 既档 join）")
d2_end, d2_rets, _ = walk_extent(0x6F6CE7D0)
emit(f"  D2 SEQ〔{len(seq_lines(0x6F6CE7D0, d2_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6CE7D0, d2_end):
    emit(l)
d2_extent_ok = (
    d2_end == 0x6F6CE865
    and [r[0] for r in d2_rets] == [0x6F6CE862]
    and rb(0x6F6CE7D9, 5) == bytes.fromhex("a174a7b66f")
    and pad_count(d2_end) == 11
    and rb(0x6F6CE870, 3) == b"\x55\x8b\xec"
)
check(
    "D2a.extent",
    d2_extent_ok,
    "[0x6f6ce7d0,0x6f6ce865) 149B·单出口 ret 8 @0x6f6ce862·cookie 0x6fb6a774 帧·尾垫 11 int3·后邻体 FUN_6f6ce870 @0x6f6ce870（e0340④ rec[+4]=FUN_6f6ce870(key[1]) join）",
)
westing_ok = cstr_at(0x6FA52B90) == b"WESTRING_WARNING_UNKNOWNDBFIELD" and cstr_at(0x6FA52BB0) == b"%s_%d"
check(
    "D2b.westring-key",
    westing_ok,
    "0x6fa52b90 内联串=\"WESTRING_WARNING_UNKNOWNDBFIELD\"（WorldEditStrings 键名·e0281 定谳F join：FUN_6f700320=键名→读值转串）；邻位 0x6fa52bb0=\"%s_%d\"（caa50 变体拼名格式键·e0249 面① join）",
)
d2_pins_ok = (
    rel_targets(0x6F6CE7EF)[1] == 0x6F6CDA40
    and rb(0x6F6CE7E3, 3) == bytes.fromhex("8b450c")
    and rel_targets(0x6F6CE7FA)[1] == 0x6F17BE80
    and rel_targets(0x6F6CE801)[1] == 0x6F6CE849
    and rb(0x6F6CE80F, 5) == bytes.fromhex("b9902ba56f")
    and rel_targets(0x6F6CE814)[1] == 0x6F700320
    and rb(0x6F6CE809, 6) == bytes.fromhex("8d95f8feffff")
    and rel_targets(0x6F6CE831)[1] == 0x6F1205D4
    and rb(0x6F1205D4, 6) == bytes.fromhex("ff25c4e5946f")
    and rel_targets(0x6F6CE844)[1] == 0x6F7029F0
    and rel_targets(0x6F6CE84D)[1] == 0x6F17BDF0
    and rel_targets(0x6F6CE85A)[1] == 0x6F771125
    and rb(0x6F6CE81C, 1) == b"\x50"
)
check(
    "D2c.pins",
    d2_pins_ok,
    "FUN_6f6cda40(Y=[ebp+0xc]) 目标库（站 0x6f6ce7ef·e0229 U-1 join）→FUN_6f17be80(目标库,X=[ebp+8]) 存在门（站 0x6f6ce7fa）非零跳 0x6f6ce849｜零→FUN_6f700320(ecx=0x6fa52b90 键名, edx=&[ebp-0x108], 0x104, 0)（站 0x6f6ce814）→Ordinal_578 thunk 0x6f1205d4（jmp [0x6f94e5c4]）(&[ebp-0x20c],0x104,&[ebp-0x108],X,this+8 dbname)（站 0x6f6ce831）→FUN_6f7029f0(&[ebp-0x20c],1) intern（站 0x6f6ce844）｜合流 FUN_6f17bdf0(目标库,X)（站 0x6f6ce84d·e0229:180 get-or-create 匿名 HDBFIELD·callers 21 站含 0x6f6ce7d0）→eax=HDBFIELD 柄·FUN_6f771125 cookie check（站 0x6f6ce85a）·ret 8",
)

# [D3] FUN_6f6ce8c0 own-body＝变体拼名行定位+float 读
emit("")
emit("[D3] FUN_6f6ce8c0 own-body 全形＝变体拼名行定位+float 读（R190 沿留①·零既档新钉）")
d3_end, d3_rets, d3_branches = walk_extent(0x6F6CE8C0)
emit(f"  D3 SEQ〔{len(seq_lines(0x6F6CE8C0, d3_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6CE8C0, d3_end):
    emit(l)
d3_extent_ok = (
    d3_end == 0x6F6CE8F2
    and [r[0] for r in d3_rets] == [0x6F6CE8EF]
    and len(d3_branches) == 0
    and pad_count(d3_end) == 14
    and rb(0x6F6CE900, 7) == bytes.fromhex("558bec6b550c6c")
)
check(
    "D3a.extent",
    d3_extent_ok,
    "[0x6f6ce8c0,0x6f6ce8f2) 50B·单出口 ret 0xc @0x6f6ce8ef·零分支单路径·尾垫 14 int3·后邻体 @0x6f6ce900（55 8b ec 6b 55 0c 6c＝0x6c 步长注册表访问形独立体不转录）",
)
d3_pins_ok = (
    rel_targets(0x6F6CE8CD)[1] == 0x6F6CAA50
    and rb(0x6F6CE8C5, 3) == bytes.fromhex("ff7510")
    and rb(0x6F6CE8CA, 3) == bytes.fromhex("ff7508")
    and rel_targets(0x6F6CE8D9)[1] == 0x6F17BF30
    and rb(0x6F6CE8D2, 3) == bytes.fromhex("8b550c")
    and rb(0x6F6CE8E1, 3) == bytes.fromhex("d95d10")
    and rel_targets(0x6F6CE8E4)[1] == 0x6F6C85E0
    and rb(0x6F6CE8E9, 3) == bytes.fromhex("d94510")
)
check(
    "D3b.pins",
    d3_pins_ok,
    "FUN_6f6caa50(this,id,Y)（站 0x6f6ce8cd·push [ebp+0x10]=Y 先/push [ebp+8]=id 后·头站级观察：c8d00(id)→4CC 串+[this+0x1a0] 门+Ordinal_578(0x6fa52bb0=\"%s_%d\")+FUN_6f6deb20([this+0x1a4],buf)＝变体拼名行定位）→FUN_6f17bf30(ecx=行, edx=X=HDBFIELD 柄)（站 0x6f6ce8d9·e0293/e0340 'F' tagged cell 读 float join）→fstp [ebp+0x10] 暂存→FUN_6f6c85e0(this,行)（站 0x6f6ce8e4·头 [this+0x1a0]==0→FUN_6f17bc40 释放·e0340 join）→fld 返回·ret 0xc",
)

# [D4] FUN_6f6d0200 own-body＝自定义记录 float 读
emit("")
emit("[D4] FUN_6f6d0200 own-body 全形＝自定义记录 float 读（R190 沿留①·e0340 既档 join）")
d4_end, d4_rets, _ = walk_extent(0x6F6D0200)
emit(f"  D4 SEQ〔{len(seq_lines(0x6F6D0200, d4_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6D0200, d4_end):
    emit(l)
d4_extent_ok = (
    d4_end == 0x6F6D0253
    and [r[0] for r in d4_rets] == [0x6F6D0225, 0x6F6D0246, 0x6F6D0250]
    and all(r[2] - r[0] == 3 for r in d4_rets)
    and pad_count(d4_end) == 13
    and rb(0x6F6D0260, 3) == b"\x55\x8b\xec"
)
check(
    "D4a.extent",
    d4_extent_ok,
    "[0x6f6d0200,0x6f6d0253) 83B·三出口 ret 4 {0x6f6d0225 未中支/0x6f6d0246 缺省支/0x6f6d0250 值支}·尾垫 13 int3·后邻体恰 FUN_6f6d0260 @0x6f6d0260（e0340① 93B 底层读核 join）",
)
d4_pins_ok = (
    rel_targets(0x6F6D020E)[1] == 0x6F6D0090
    and rb(0x6F6D0209, 2) == bytes.fromhex("6a00")
    and rel_targets(0x6F6D021C)[1] == 0x6F6CDD90
    and rel_targets(0x6F6D0219)[1] == 0x6F6D0228
    and rb(0x6F6D0228, 2) == bytes.fromhex("8b07")
    and rb(0x6F6D022A, 3) == bytes.fromhex("ff7304")
    and rb(0x6F6D022D, 3) == bytes.fromhex("ff5008")
    and rel_targets(0x6F6D0232)[1] == 0x6F6E6090
    and rb(0x6F6D0237, 3) == bytes.fromhex("83f802")
    and rb(0x6F6D023C, 6) == bytes.fromhex("d98610040000")
    and rb(0x6F6D0249, 3) == bytes.fromhex("d94610")
)
check(
    "D4b.pins",
    d4_pins_ok,
    "FUN_6f6d0090(this,块,0) 查址核（站 0x6f6d020e·建槽旗=0·e0340④ join）→零→FUN_6f6cdd90(块)（站 0x6f6d021c·头站级观察：[this+0x28] 父库→FUN_6f6ddd80 门→FUN_6f6d0200(父库) 递归·体级归 e0340 沿留③域窗）｜非零→mov eax,[edi] vt+call [eax+8]（vt slot2·实参 push [ebx+4]=块 field 键跨调不弹栈→由 FUN_6f6e6090 ret 4 弹出＝FUN_6f6ce870 同款转发形）→FUN_6f6e6090 字段类型名读（站 0x6f6d0232·e0340①⑨ join·18 caller 含 FUN_6f6d0200）→cmp eax,2 门（站 0x6f6d0237）==2→fld [esi+0x410]（DAT_6fbb81d4 全局缺省 slot·e0340④ join）｜≠2→fld [esi+0x10]（值 dword slot·e0340④ join）·ret 4",
)

# [D5] FUN_6f6d57e0 own-body＝槽对象 vt slot3 域判包装
emit("")
emit("[D5] FUN_6f6d57e0 own-body 全形＝槽对象 vt slot3 域判包装（R190 沿留①·R189 复钉+e0229/e0340 join）")
d5_end, d5_rets, _ = walk_extent(0x6F6D57E0)
emit(f"  D5 SEQ〔{len(seq_lines(0x6F6D57E0, d5_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6D57E0, d5_end):
    emit(l)
d5_extent_ok = (
    d5_end == 0x6F6D5800
    and [r[0] for r in d5_rets] == [0x6F6D57ED, 0x6F6D57FD]
    and all(r[2] - r[0] == 3 for r in d5_rets)
    and pad_count(d5_end) == 0
    and rb(0x6F6D5800, 8) == bytes.fromhex("558bec6a00ff7508")
)
check(
    "D5a.extent",
    d5_extent_ok,
    "[0x6f6d57e0,0x6f6d5800) 32B·双出口 ret 4 {0x6f6d57ed 零支/0x6f6d57fd 直穿支}·尾垫 0（无缝直落）·后邻体 FUN_6f6d5800 @0x6f6d5800（55 8b ec 6a 00 ff 75 08＝同构包装形·独立体不转录）",
)
d5_pins_ok = (
    rb(0x6F6D57E3, 2) == bytes.fromhex("8b01")
    and rb(0x6F6D57E5, 3) == bytes.fromhex("ff500c")
    and rel_targets(0x6F6D57EA)[1] == 0x6F6D57F0
    and rel_targets(0x6F6D57F7)[1] == 0x6F6D5740
    and rb(0x6F6D57F0, 2) == bytes.fromhex("6a00")
    and rb(0x6F6D57F2, 3) == bytes.fromhex("ff7508")
)
check(
    "D5b.pins",
    d5_pins_ok,
    "mov eax,[ecx]+call [eax+0xc]（vt slot3·R189「slot3 虚调包装体形 [ecx]→[eax+0xc] call」复钉全符）→零→pop ebp ret 4 返 0｜非零→push 0+push [ebp+8]+call FUN_6f6d5740（站 0x6f6d57f7·e0229 U-1 在库查薄链 join·head 复验三环 FUN_6f6c8d00→FUN_6f6cda40→FUN_6f17bd90）→eax 直穿·ret 4＝e0340「域判」机理定谳＝id 经槽对象所属库 FUN_6f6d5740(id,0) 在库查存在性",
)

# [N] 邻体观察（站级·体级不转录）
emit("")
emit("[N] 邻体观察（站级 join·各体级归其域窗）")
n1 = (
    rb(0x6F6CE870, 3) == b"\x55\x8b\xec"
    and rel_targets(0x6F6CE87D)[1] == 0x6F6E6090
    and rel_targets(0x6F6CE884)[1] == 0x6F6C62F0
    and rb(0x6F6CE88A, 3) == bytes.fromhex("c20400")
)
check(
    "N1.FUN_6f6ce870",
    n1,
    "FUN_6f6ce870 17B 转发形＝vt[2]([ebp+8])→FUN_6f6e6090→FUN_6f6c62f0 有效门→ret 4（e0340④ rec[+0x004]=FUN_6f6ce870(key[1]) join·体级不转录）",
)
n2 = (
    rel_targets(0x6F6CAA70)[1] == 0x6F6C8D00
    and rb(0x6F6CAA83, 5) == bytes.fromhex("68b02ba56f")
    and rel_targets(0x6F6CAA94)[1] == 0x6F1205D4
    and rel_targets(0x6F6CAAA9)[1] == 0x6F6DEB20
)
check(
    "N2.FUN_6f6caa50-head",
    n2,
    "caa50 头站级观察＝FUN_6f6c8d00(id)→4CC 串（站 0x6f6caa70）+[edi+0x1a0] 门+Ordinal_578(0x6fa52bb0=\"%s_%d\")（站 0x6f6caa94）+FUN_6f6deb20([edi+0x1a4],buf)（站 0x6f6caaa9）＝变体拼名行定位形（e0249 面① join·体级不转录）",
)
n3 = rb(0x6F6C85E3, 6) == bytes.fromhex("83b9a0010000") and rel_targets(0x6F6C85EF)[1] == 0x6F17BC40
check(
    "N3.FUN_6f6c85e0-head",
    n3,
    "c85e0 头站级观察＝[ecx+0x1a0]==0 门→FUN_6f17bc40([ebp+8]) 释放（e0340「FUN_6f17bc40 释临时句柄」join·体级不转录）",
)
n4 = (
    rb(0x6F6CDD9D, 3) == bytes.fromhex("8b4e28")
    and rel_targets(0x6F6CDDA7)[1] == 0x6F6DDD80
    and rel_targets(0x6F6CDDA4)[0] == "push"
    and rel_targets(0x6F6CDDB4)[1] == 0x6F6D0200
)
check(
    "N4.FUN_6f6cdd90-head",
    n4,
    "cdd90 头站级观察＝[esi+0x28] 父库→FUN_6f6ddd80(父库,块,0) 门（站 0x6f6cdda7）→FUN_6f6d0200(父库,块) 递归（站 0x6f6cddb4）＝父库递归缺省形（e0340 沿留③体级归其域窗·本刀仅站级观察）",
)
n5 = (
    rel_targets(0x6F6D575D)[1] == 0x6F6C8D00
    and rel_targets(0x6F6D5765)[1] == 0x6F6CDA40
    and rel_targets(0x6F6D576F)[1] == 0x6F17BD90
)
check(
    "N5.FUN_6f6d5740-head",
    n5,
    "d5740 头站级观察＝FUN_6f6c8d00(id)→FUN_6f6cda40([ebp+0xc])（站 0x6f6d5765）→FUN_6f17bd90(目标库,&键串)（站 0x6f6d576f）＝e0229 U-1「在库查薄链」三环复验全符（体级不转录·E-0229 目标库解析体未开沿留承原样）",
)
n6 = rb(0x6F6D5800, 8) == bytes.fromhex("558bec6a00ff7508")
check("N6.FUN_6f6d5800-head", n6, "d5800 头＝55 8b ec 6a 00 ff 75 08（push 0+push [ebp+8] 同构包装形·独立体不转录·体级按需）")

# [D6] 语境闭环
emit("")
emit("[D6] slot3 缺省变体链语境闭环＝五体纵深全闭（R190 沿留①兑现）")
emit(
    "  slot3 FUN_6f6ceba0（R189 增补五十五 D·八 DB 类共享）缺省变体支 FUN_6f6ceb40（R190 增补五十六 A）纵深："
    "FUN_6f6cc370（D1·带选择子 {0=主带/i+1=自定义记录序/-1=无}）→FUN_6f6ce7d0（D2·cda40(Y) 目标库+惰建 WESTRING_WARNING_UNKNOWNDBFIELD 组合名+FUN_6f17bdf0 HDBFIELD 柄）→"
    "FUN_6f6ce8c0（D3·caa50 \"%s_%d\" 变体拼名行+FUN_6f17bf30 float 读+FUN_6f6c85e0 释放）＝缺省变体取值支；"
    "命中支 FUN_6f6cdc00（R190 D4）→FUN_6f6d0200（D4·d0090 查址+vt slot2 类型门 {2→rec+0x410 全局缺省/≠2→rec+0x10 值}·未中→FUN_6f6cdd90 父库递归）；"
    "id 查 FUN_6f6cd480（R190 D3）未中→FUN_6f6d57e0（D5·vt slot3→FUN_6f6d5740 在库查域判）＝R190 沿留①「D1 尾查三 callee＋换算体＋slot3 虚调包装体」全兑现＝WorldEdit 对象数据属性取值链纵深闭"
)
check("D6.closure", d1_extent_ok and d2_extent_ok and d3_extent_ok and d4_extent_ok and d5_extent_ok, "五体 extent 全立＋R190 既钉五站复验＝链纵深闭合")

emit("")
emit("[X] 裁定")
emit(
    "  R190 沿留①五体处置＝①FUN_6f6cc370 本刀新钉（零既档·104B 三出口·be80 门+0x108 记录带扫描＝带选择子解析）"
    "②FUN_6f6ce7d0 本刀新钉（e0229e 伪码既档 join+e0229:180 bdf0 族 join·149B·WESTRING_WARNING_UNKNOWNDBFIELD 惰建路径机械坐实）"
    "③FUN_6f6ce8c0 本刀新钉（零既档·50B 零分支·caa50+bf30+c85e0 变体拼名行 float 读）"
    "④FUN_6f6d0200 本刀新钉（e0340④① 站级 join·83B 三出口·d0090+vt slot2 类型门+0x410/0x10 float 支+父库递归缺省）"
    "⑤FUN_6f6d57e0 本刀新钉（R189 包装形复钉+e0229 薄链/e0340 域判 join·32B 双出口无缝尾）＝R190 沿留①就此闭合"
)
emit(
    "  精化笔＝R190 D1「FUN_6f6ce7d0(this,变体,槽基址) 行柄」按机器读数精化为「thiscall (ecx=DB 单例, 栈 X=字段名, Y=选择子)·返回 HDBFIELD 柄」"
    "（push 序 edi 先/esi 后＝callee 参1=X 参2=Y·与 R190 摘要语序相反；行柄实为 FUN_6f17bdf0 HDBFIELD 柄·Y 经 FUN_6f6cda40 目标库解析）·历史节原文不回改"
)
emit(
    "  勘正笔＝e0229:179「字段 accessor ctor FUN_6f6ce7d0 …体级（raw d#0）」raw 引号错位（伪码实载 e0229e raw）"
    "＋Ghidra 伪码漏 FUN_6f700320 的 edx=&buf2 参与漏 ecx=键名 0x6fa52b90 字面（本刀机器读数精化）·历史节原文不回改"
)
emit("")
emit("[J] join 与沿留")
emit(
    "  join＝e0229:180 FUN_6f17bdf0 get-or-create 匿名 HDBFIELD（callers 21 站含 0x6f6ce7d0·本刀站级复验）／e0229 U-1 FUN_6f6d5740 在库查薄链三环（head 复验）／"
    "e0281 定谳F FUN_6f700320＝键名→WorldEditStrings 读值转串（0x6fa52b90 键名坐实）／e0293+e0340 FUN_6f17bf30 'F' tagged cell 读 float／"
    "e0340④ FUN_6f6d0090 查址核+rec+0x410 全局缺省/rec+0x10 值 slot／e0340①⑨ FUN_6f6e6090 字段类型名读封装（18 caller 含 FUN_6f6d0200·返值 ==2 门本刀新跟踪）／"
    "e0340 FUN_6f17bc40 释临时句柄（c85e0 头）／e0249 面① 变体拼名（caa50 \"%s_%d\"）＝全部既档引用零重证"
)
emit(
    "  沿留移交（R192 起）＝①槽对象（[DB+0x1d4+i*8] 槽基对象）vt slot3 getter 体＋FUN_6f6d5800 同构包装形 own-body（本刀邻体观察·按需）"
    "②FUN_6f6cdd90 own-body（e0340 沿留③承原样·本刀仅站级观察父库递归形）③FUN_6f6caa50/FUN_6f6deb20 own-body（变体拼名行定位链·本刀站级观察）"
    "④FUN_6f6e6090 返值类型码 ==2 门业务语义（本刀新观察·类型名表域窗按需）⑤R190 沿留②–⑪承原样＋E-0229「FUN_6f6d5740 目标库解析体（FUN_6f6c8d00/FUN_6f6cda40）未开」承原样"
    "（本刀 d5740 head 三环复验·cda40 体未动）＝R190 沿留①就此闭合·本刀落库即收班不自任接续〔落库即补位制〕"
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
