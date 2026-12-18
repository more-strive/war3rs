# -*- coding: utf-8 -*-
"""RENDER-SLOTV3-EV 探针（render worldrender 线·R191 沿留①）：槽对象 vt slot3 getter 面＝
CCustomData 类族 slot3 装配体＋共享尾＋双槽环 setter＋FUN_6f6d5800 同构包装形 own-body——
COL→RTTI 类族全表（CCustomData 基类裸 ret slot3＋七派生装配 stub）＋七 stub 同构体
（29B/8 条·push [ecx+8]+push 0+getter_A+setter[DB_A+0x1d4]=[this+8]+getter_B+jmp 共享尾）
＋FUN_6f6e24a0 共享尾（32B·d40a0([DB_B+0x1cc],0)+d4010([DB_B+0x1f4],0)）＋FUN_6f6e4420
双槽环 setter（18B·[this+0x1d4+i*8]=obj·E8 恰 7 站全在 stub 族）＋FUN_6f6d5800（14B·
FUN_6f6d5740(this,id,0) 薄转发）＋单例 getter↔DAT↔ctor 全表（13 单例·e0340⑦⑨ 懒单例
访问器族 join·e0229 ctor 全表 join）。

用法：
  python -I evidence/parsers/probe_render_slotv3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_slotv3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_slotv3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝R191 沿留①「槽对象 vt slot3 getter 体＋FUN_6f6d5800 同构包装形」全库零在档：
d5800/6f6e24a0/6f6e4420/stub 族/CCustomData 4 槽族类名全零既档；join＝e0340⑤「CCustom*Data 七族
vtable 常量全表」(10 槽包装族·CCustomUnitData 0x6fa4ddec 对合)＋e0340①「CCustomObjectData 布局
[+0x24]/[+0x28]」＋e0340⑦⑨「懒单例访问器 133B 族+ctor {6f6c05f0,6f6bf480} 对」＋e0340④「d0090
查址核 this 布局」＋e0229 七 DB ctor 全表＋R189 C2 单例 getter 四 DAT＋R191 d57e0 派发形）＝空洞
成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-slotv3-ev.txt")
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


def rd_dword(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def rel_target(va):
    o = va2off(secs, va)
    for ins in md.disasm(data[o : o + 16], va):
        if len(ins.operands) == 1 and ins.operands[0].type == X86_OP_IMM:
            return ins.mnemonic, ins.operands[0].imm & 0xFFFFFFFF, ins.size
        return ins.mnemonic, None, ins.size
    return None, None, 0


def cstr_at(va, cap=70):
    b = rb(va, cap)
    z = b.find(b"\x00")
    return b[: z if z >= 0 else cap]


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


def walk_end(start_va, stop_jmp=False, window=0x200):
    """线性走查至 ret（或 jmp·stub 尾形）真界。"""
    o = va2off(secs, start_va)
    for ins in md.disasm(data[o : o + window], start_va):
        if ins.mnemonic.startswith("ret") or (stop_jmp and ins.mnemonic == "jmp"):
            return ins.address + ins.size, ins.address
    return None, None


def col_name(vt):
    """vt−4→COL(sig 0)→+12 TD→TD+8 内联名串（零桥教训 142 配方）。"""
    col = rd_dword(vt - 4)
    if col is None or not (0x6F000000 <= col < 0x70000000):
        return None
    if rd_dword(col) != 0:
        return None
    td = rd_dword(col + 12)
    if td is None or not (0x6F000000 <= td < 0x70000000):
        return None
    nm = cstr_at(td + 8)
    return nm if nm and nm.startswith(b".?A") else None


# [S1] COL→RTTI 类族全表（4 槽 CCustomData 族 9 类·槽位/类名机械钉死）
FAMILY = [
    # (vt, expect_slot3, expect_name)
    (0x6FA4DCFC, 0x6F688250, b".?AVCUnitDatabase@@"),
    (0x6FA4DD10, 0x6F6993D0, b".?AVCCustomData@@"),
    (0x6FA4DD24, 0x6F699440, b".?AVCUnitCustomData@@"),
    (0x6FA4DD38, 0x6F699420, b".?AVCItemCustomData@@"),
    (0x6FA4DD4C, 0x6F699390, b".?AVCAbilityCustomData@@"),
    (0x6FA4DD60, 0x6F6993B0, b".?AVCBuffCustomData@@"),
    (0x6FA4DD74, 0x6F699460, b".?AVCUpgradeCustomData@@"),
    (0x6FA4DD88, 0x6F6993E0, b".?AVCDestructableCustomData@@"),
    (0x6FA4DD9C, 0x6F699400, b".?AVCDoodadCustomData@@"),
]
emit("")
emit("[S1] COL→RTTI 类族全表（vt−4→COL sig0→+12 TD→TD+8 内联名·4 槽表节奏 0x14B）")
ok = True
for vt, s3, nm in FAMILY:
    got_s3 = rd_dword(vt + 0xC)
    got_nm = col_name(vt)
    good = got_s3 == s3 and got_nm == nm
    ok = ok and good
    emit(f"  vt=0x{vt:08x} slot3=0x{got_s3:08x} name={got_nm.decode() if got_nm else '?'}{'✓' if good else '✗'}")
check("S1.class-family", ok, "CCustomData 基类（slot3=裸 ret 0x6f6993d0）＋七派生（slot3=装配 stub 七站）＋CUnitDatabase 对照行＝9 类全符")

# [D1] FUN_6f6d5800 own-body＝在库查薄链薄转发（R191 沿留①·零既档新钉）
emit("")
emit("[D1] FUN_6f6d5800 own-body 全形＝FUN_6f6d5740(this,id,0) 薄转发（R191 沿留①·零既档新钉）")
d1_end, d1_ret = walk_end(0x6F6D5800)
emit(f"  D1 SEQ〔{len(seq_lines(0x6F6D5800, d1_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6D5800, d1_end):
    emit(l)
d1_ok = (
    d1_end == 0x6F6D5811
    and d1_ret == 0x6F6D580E
    and rb(0x6F6D5800, 3) == b"\x55\x8b\xec"
    and rb(0x6F6D5803, 2) == bytes.fromhex("6a00")
    and rb(0x6F6D5805, 3) == bytes.fromhex("ff7508")
    and rel_target(0x6F6D5808)[1] == 0x6F6D5740
    and pad_count(d1_end) == 15
    and rb(0x6F6D5820, 3) == b"\x55\x8b\xec"
)
check(
    "D1a.extent",
    d1_ok,
    "[0x6f6d5800,0x6f6d5811) 14B·单出口 ret 4 @0x6f6d580e·尾垫 15 int3·后邻体 @0x6f6d5820＝push 0+push [ebp+8]+call FUN_6f6d5740＝R191 D5 直穿支同构（省 vt slot3 派发·this 直用）＝R191「同构包装形」复钉全符",
)

# [D2] CCustomData 基类 slot3＝裸 ret（stub 0x6f6993d0）
emit("")
emit("[D2] CCustomData 基类 slot3＝裸 ret stub（0x6f6993d0）")
o = va2off(secs, 0x6F6993D0)
emit(f"  bytes@0x6f6993d0: {data[o:o+8].hex(' ')}")
d2_ok = data[o] == 0xC3 and rd_dword(0x6FA4DD1C) == 0x6F6993D0
check(
    "D2.base-slot3",
    d2_ok,
    "0x6f6993d0＝单字节 c3（裸 ret·无序言形）＝CCustomData 基类 slot3（vt 0x6fa4dd10+0xc→表 dword 0x6fa4dd1c 机械钉）＝基类缺省 no-op",
)

# [D3] 七派生装配 stub own-body（同构 29B/8 条·仅双 getter 配对各异）
STUBS = [
    # (stub, getter_A, getter_B, class)
    (0x6F699440, 0x6F706020, 0x6F7060B0, "CUnitCustomData"),
    (0x6F699420, 0x6F704510, 0x6F7060B0, "CItemCustomData"),
    (0x6F699390, 0x6F7004D0, 0x6F700560, "CAbilityCustomData"),
    (0x6F6993B0, 0x6F700B90, 0x6F700C20, "CBuffCustomData"),
    (0x6F699460, 0x6F7061B0, 0x6F7062D0, "CUpgradeCustomData"),
    (0x6F6993E0, 0x6F702730, 0x6F7027C0, "CDestructableCustomData"),
    (0x6F699400, 0x6F702AC0, 0x6F702B50, "CDoodadCustomData"),
]
emit("")
emit("[D3] 七派生装配 stub own-body（同构体形·slot3 派发面＝R191 d57e0 [eax+0xc] 兑现）")
ok = True
for st, ga, gb, cls in STUBS:
    end, _ = walk_end(st, stop_jmp=True)
    lines = seq_lines(st, end)
    emit(f"  [{cls}] stub 0x{st:08x} SEQ〔{len(lines)} 条〕")
    for l in lines:
        emit(l)
    good = (
        end == st + 29
        and rb(st, 3) == bytes.fromhex("ff7108")
        and rb(st + 3, 2) == bytes.fromhex("6a00")
        and rel_target(st + 5)[1] == ga
        and rel_target(st + 12)[1] == 0x6F6E4420
        and rel_target(st + 17)[1] == gb
        and rel_target(st + 24)[0] == "jmp"
        and rel_target(st + 24)[1] == 0x6F6E24A0
        and rb(st + 10, 2) == bytes.fromhex("8bc8")
        and rb(st + 22, 2) == bytes.fromhex("8bc8")
    )
    ok = ok and good
    emit(f"    [{'PASS' if good else 'FAIL'}] {cls}.stub 0x{st:08x} [0x{st:08x},0x{end:08x}) 29B/8 条·getter_A=0x{ga:08x} setter=0x6f6e4420 getter_B=0x{gb:08x} tail=0x6f6e24a0")
check(
    "D3.stub-family",
    ok,
    "七 stub 同构体形全符＝push [ecx+8]（[this+8] 待装对象）+push 0（i=0 band0）+call getter_A（裸 ret 不弹栈·2 参留给 setter）+mov ecx,eax+call FUN_6f6e4420（setter(this=DB_A,0,[this+8])＝[DB_A+0x1d4]=[this+8]）+call getter_B+mov ecx,eax+jmp FUN_6f6e24a0＝R191 沿留①「槽对象 vt slot3 getter 体」兑现＝七类各自把 [this+8] 装入本族 DB_A band0＋对 getter_B 的 DB_B 初始化",
)

# [D4] FUN_6f6e24a0 共享尾 own-body（零既档新钉）
emit("")
emit("[D4] FUN_6f6e24a0 共享尾 own-body＝getter_B DB 双子对象重建（零既档新钉）")
d4_end, d4_ret = walk_end(0x6F6E24A0)
emit(f"  D4 SEQ〔{len(seq_lines(0x6F6E24A0, d4_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6E24A0, d4_end):
    emit(l)
d4_ok = (
    d4_end == 0x6F6E24BF
    and d4_ret == 0x6F6E24BE
    and rb(0x6F6E24A0, 2) == b"\x56\x8b"
    and rb(0x6F6E24A5, 6) == bytes.fromhex("8d8ecc010000")
    and rel_target(0x6F6E24AB)[1] == 0x6F6D40A0
    and rb(0x6F6E24B2, 6) == bytes.fromhex("8d8ef4010000")
    and rel_target(0x6F6E24B8)[1] == 0x6F6D4010
    and pad_count(d4_end) == 1
)
check(
    "D4a.extent",
    d4_ok,
    "[0x6f6e24a0,0x6f6e24bf) 31B·裸 ret @0x6f6e24be·尾垫 1 int3＝FUN_6f6d40a0(ecx=[DB_B+0x1cc], 0)+FUN_6f6d4010(ecx=[DB_B+0x1f4], 0)＝getter_B 返回 DB_B 的 +0x1cc/+0x1f4 两子对象重建原语（143B 孪生体·站级 join）·返值＝d4010 尾 eax（环残值·语义沿留）＝R191 d57e0 test eax 门值源",
)

# [D5] FUN_6f6e4420 双槽环 setter own-body（零既档新钉·E8 恰 7 站全在 stub 族）
emit("")
emit("[D5] FUN_6f6e4420 双槽环 setter own-body（零既档新钉·E8 caller 恰 7 站全在 stub 族）")
d5_end, d5_ret = walk_end(0x6F6E4420)
emit(f"  D5 SEQ〔{len(seq_lines(0x6F6E4420, d5_end))} 条·capstone 机器解码零手抄〕")
for l in seq_lines(0x6F6E4420, d5_end):
    emit(l)
d5_ok = (
    d5_end == 0x6F6E4434
    and d5_ret == 0x6F6E4431
    and rb(0x6F6E4423, 3) == bytes.fromhex("8b4508")
    and rb(0x6F6E4426, 3) == bytes.fromhex("8b550c")
    and rb(0x6F6E4429, 7) == bytes.fromhex("8994c1d4010000")
    and pad_count(d5_end) == 12
)
# E8 caller census
sva = raw = n = None
for name, s, vsize, r, rsize in secs:
    if name == ".text":
        sva, raw, n = s, r, min(vsize, rsize)
blob = data[raw : raw + n]
callers = []
k = 0
while True:
    j = blob.find(b"\xe8", k)
    if j < 0 or j + 5 > n:
        break
    k = j + 1
    rel = struct.unpack_from("<i", blob, j + 1)[0]
    site = sva + j
    if site + 5 + rel == 0x6F6E4420:
        callers.append(site)
stub_sites = {st + 12 for st, _, _, _ in STUBS}
d5_ok = d5_ok and len(callers) == 7 and set(callers) == stub_sites
emit(f"  E8 caller census: {len(callers)} 站 {['0x%08x' % c for c in callers]}")
check(
    "D5a.extent",
    d5_ok,
    "[0x6f6e4420,0x6f6e4434) 18B/5 条·单出口 ret 8 @0x6f6e4431·尾垫 12 int3＝mov eax,[ebp+8](i)+mov edx,[ebp+0xc](obj)+mov [ecx+eax*8+0x1d4],edx+ret 8＝[DB+0x1d4+i*8]=obj 双槽环唯一写站（E8 全库恰 7 站＝七 stub 内 0x6f69939c/3bc/3ec/40c/42c/44c/46c）＝R189 双槽环「槽基 [this+0x1d4+edi*8]」写方闭",
)

# [D6] 单例 getter↔DAT↔ctor 全表（e0340⑦⑨ 懒单例访问器族 join）
GETTERS = [
    # (getter, DAT, ctor, note)
    (0x6F7004D0, 0x6FBED494, 0x6F6BF400, "CAbilityDB（e0229 ctor join·e0340⑦ byte 复验）"),
    (0x6F700560, 0x6FBED4B4, 0x6F6BF480, "元数据库-1（e0340①⑨ ctor join）"),
    (0x6F700B90, 0x6FBED498, 0x6F6BF500, "CBuffDB（e0229 ctor join）"),
    (0x6F700C20, 0x6FBED4B8, 0x6F6BF580, "CBuffMetaDB（e0229 元表 ctor join）"),
    (0x6F702730, 0x6FBED478, 0x6F6BF810, "CDestructableDB（e0229 ctor join）"),
    (0x6F7027C0, 0x6FBED4AC, 0x6F6BF8D0, "辅库 ctor（新观察·e0229 未列）"),
    (0x6F702AC0, 0x6FBED474, 0x6F6BF8F0, "CDoodadDB（e0229 ctor join）"),
    (0x6F702B50, 0x6FBED4B0, 0x6F6BFA70, "辅库 ctor（新观察·e0229 未列）"),
    (0x6F704510, 0x6FBED47C, 0x6F6BFAE0, "CItemDB（e0229 ctor join·R189 C2 DAT 复验）"),
    (0x6F706020, 0x6FBED470, 0x6F6C0380, "CUnitDB（e0229 ctor join·R189 C2 DAT 复验）"),
    (0x6F7060B0, 0x6FBED4A8, 0x6F6C0460, "辅库 ctor（新观察·e0229 未列·CUnit/CItem stub 共享 getter_B）"),
    (0x6F7061B0, 0x6FBED49C, 0x6F6C04E0, "CUpgradeDB（e0229 ctor join·R189 C2 DAT 复验）"),
    (0x6F7062D0, 0x6FBED4BC, 0x6F6C05F0, "元数据库-2（e0340①⑨ ctor join）"),
]
emit("")
emit("[D6] 单例 getter↔DAT↔ctor 全表（13 单例·mov eax,[DAT] 尾值+mov ecx,eax 后首 call 机械提取）")
ok = True
for g, dat, ctor, note in GETTERS:
    o = va2off(secs, g)
    got_dat = None
    got_ctor = None
    prev_ecx = False
    for ins in md.disasm(data[o : o + 0x120], g):
        if ins.mnemonic == "call" and got_ctor is None and prev_ecx:
            got_ctor = ins.operands[0].imm & 0xFFFFFFFF
            break
        if ins.mnemonic == "mov" and ins.op_str.startswith("eax, dword ptr [0x"):
            got_dat = int(ins.op_str.split("0x")[1].rstrip("]"), 16)
        prev_ecx = ins.mnemonic == "mov" and ins.op_str == "ecx, eax"
    good = got_dat == dat and got_ctor == ctor
    ok = ok and good
    emit(f"  getter 0x{g:08x}: DAT=0x{got_dat:08x} ctor=0x{got_ctor:08x} {note}{'✓' if good else '✗'}")
check("D6.getter-table", ok, "13 单例 getter DAT/ctor 全表机械提取全符＝e0340⑦⑨ 懒单例访问器族 join＋e0229 七 DB ctor join＋R189 C2 四 DAT join＋三辅库 ctor 新观察（0x6f6bf8d0/0x6f6bfa70/0x6f6c0460·ctor 体级归 e0229 域窗）")

# [N] 邻体站级观察
emit("")
emit("[N] 邻体站级观察（体级不转录·各归其域窗）")
n1_end, _ = walk_end(0x6F6D40A0)
n2_end, _ = walk_end(0x6F6D4010)
n1 = n1_end == 0x6F6D412F and n2_end == 0x6F6D409F
emit(f"  FUN_6f6d40a0 [0x6f6d40a0,0x6f6d412f) 143B·ret 4／FUN_6f6d4010 [0x6f6d4010,0x6f6d409f) 143B·ret 4＝孪生对（[esi+4] 子对象+[esi+0x10] 清零+[esi+0x18] 计数×0xc 步长环·站级观察）")
check(
    "N1.d40-twins",
    n1,
    "d40a0/d4010＝DB_B +0x1cc/+0x1f4 子对象重建孪生体 143B×2（体级归 DB 域窗沿留·本刀仅 extent/体形站级）",
)

# [D7] 语境闭环
emit("")
emit("[D7] R191 d57e0 派发面语境闭环＝slot3 getter 面兑现")
emit(
    "  FUN_6f6d57e0(槽对象, id)（R191 D5·[ecx]→call [eax+0xc]）派发面＝CCustomData 类族 vt slot3（S1 全表）："
    "基类 CCustomData＝裸 ret no-op｜七派生 C*CustomData＝装配 stub（D3）＝[DB_A+0x1d4]=[this+8]（D5 setter 唯一写站·band0）"
    "+FUN_6f6e24a0（D4·getter_B DB_B 双子对象重建）＝stub 返值＝d4010 尾 eax＝d57e0 test eax 门值源；"
    "非零→FUN_6f6d5740(eax,id,0)（R191 D5·e0229 在库查薄链）＝R191 沿留①「槽对象 vt slot3 getter 体」兑现＋"
    "「FUN_6f6d5800 同构包装形」兑现（D1·d5740(this,id,0) 直转发）＝R191 沿留①就此闭合"
)
check("D7.closure", d1_ok and d4_ok and d5_ok, "d5800/共享尾/setter 三 own-body 全立＋stub 族七站全符＝派发面闭")

emit("")
emit("[X] 裁定")
emit(
    "  R191 沿留①两件处置＝①槽对象 vt slot3 getter 体＝本刀新钉（CCustomData 类族 COL→RTTI 全表 9 类＋基类裸 ret＋七派生装配 stub own-body 七站＋共享尾 FUN_6f6e24a0＋双槽环 setter FUN_6f6e4420·E8 恰 7 站闭）"
    "②FUN_6f6d5800 同构包装形 own-body＝本刀新钉（14B 薄转发 d5740(this,id,0)·R191 D5 直穿支同构复钉）＝R191 沿留①就此闭合"
)
emit(
    "  精化笔＝R191「槽对象（[DB+0x1d4+i*8] 槽基对象）」按本刀机械读数精化＝双槽环值域由七 stub 装配链写入〔setter(this=DB_A,0,[this+8])〕＝"
    "槽位存储对象＝装配链 [CCustomData 族 this+8]（类属与嵌套关系＝e0229 CCustom*Data 域窗沿留·本刀仅机械面）·历史节原文不回改"
)
emit(
    "  join＝e0340⑤「CCustom*Data 七族 vtable 常量全表」（10 槽包装族·CCustomUnitData 0x6fa4ddec/CCustomItemData 0x6fa4de14 与本刀 4 槽族并存互证）＋"
    "e0340①「CCustomObjectData 布局 [+0x24] 脏旗/[+0x28] 父库·基构造体 FUN_6f6bf790」＋e0340④「d0090 查址核 this 布局」＋"
    "e0340⑦⑨「懒单例访问器 133B 族＋ctor {6f6c05f0,6f6bf480} 对」＋e0229 七 DB ctor 全表＋R189 C2 单例 getter 四 DAT＋R191 d57e0 派发形＝全部既档引用零重证"
)
emit("")
emit("[J] join 与沿留")
emit(
    "  沿留移交（R194 起）＝①FUN_6f6d40a0/FUN_6f6d4010 143B 孪生体 own-body（DB_B 子对象重建环·本刀站级观察·DB 域窗按需）"
    "②FUN_6f6d4010 返值语义（d57e0 test eax 门值源＝环残值/约定·运行期窗或域窗）③三辅库 ctor {0x6f6bf8d0/0x6f6bfa70/0x6f6c0460} 体级（e0229 域窗按需）"
    "④CCustomData 族 [+8] 对象类属与装配链嵌套关系（e0229 CCustom*Data 域窗）⑤R192 SIFLD 沿留①–⑤承原样＋R191 沿留②–⑤承原样"
    "＝R191 沿留①就此闭合·本刀落库即收班不自任接续〔落库即补位制〕"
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
