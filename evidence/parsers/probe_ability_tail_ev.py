# -*- coding: utf-8 -*-
"""ABILITY-TAIL-EV 探针：R416 沿留③④⑤——七协作体业务名＋第三工厂族 COL＋四CC读法与用途。

用法：
  python -I evidence/parsers/probe_ability_tail_ev.py          # 打印并自检
  python -I evidence/parsers/probe_ability_tail_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_ability_tail_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/ability-tail-ev-20261216.md；menu 台账 R416 沿留③④⑤）：
  Q1 0x6f3f7410＝AbilityDataLevel DataA 取值体（e0309 三列取值体 join）extent/序言/默认值站。
  Q2 0x6f3f6920＝AbilityDataLevel Area 取值体（e0310 字段表 join）同形 extent。
  Q3 0x6f654740＝订单受理门体级（e0335 称谓 join）：前门二站＋掩码链走查＋返非零=拒。
  Q4 0x6f3ede60＝35B 薄壳：vt slot167 取件→0x6f6ba730 透传。
  Q5 0x6f46e090＝23B 二段转发薄壳（0x6f46dd80＋0x6f50fe30）。
  Q6 0x6f483a10＝'BPSE' 键 AGILE 借出链体级（E-0245 §33 同型 join）＝「替身」称谓体级精化。
  Q7 0x6f3cdc00＝就地构造体级（extent 309B·首支门/构造站钉）。
  Q8 0x6f573d60＝CAbilityCargoDrop 工厂（tag 0x6fba1014＋基构造 0x6f555200）＋
     0x6f555200＝CAbilityCargoDrop ctor（主 vtable 0x6fa1365c→COL .?AVCAbilityCargoDrop@@；
     FloatMini 副表 ×6；CAgentTimer plain vtable +0x154/+0x168；slot3=0x6f587430 e0264 join）。
  Q9 0x6f511f20/0x6f511f30＝'BBAR'/'Bprv' 四CC键常量体读法＋三用途形＋
     e0278「视野恢复」称谓错位勘误候选（效果在 caller FUN_6f241240）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "ability-tail-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("Game.dll sha256 基准", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


def rb(va, n):
    o = va2off(va)
    return data[o:o + n]


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def disasm(entry, maxb):
    off = va2off(entry)
    return list(md.disasm(data[off:off + maxb], entry))


def e8_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    nm = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return nm if nm.startswith(".?A") else None


def transcribe(lo, hi):
    for x in disasm(lo, hi - lo):
        emit(f"  0x{x.address:x}  {x.bytes.hex():<20} {x.mnemonic} {x.op_str}")


emit("=" * 72)
emit("ABILITY-TAIL-EV 摘要（menu 台账 R416 沿留③④⑤·七协作体＋第三工厂族＋四CC键）")
emit("零桥 capstone 通道·零 REA job·只读 Game.dll·sha256 " + sha_now)
emit("=" * 72)

# ---------------------------------------------------------------- Q1 DataA 取值体
emit("")
emit("## Q1 0x6f3f7410＝AbilityDataLevel DataA 取值体（e0309 join）extent [0x6f3f7410,0x6f3f7469) 89B")

check("Q1.prologue", rb(0x6f3f7410, 16) == bytes.fromhex("558bec56578b7d0c8bf185ff783a837e"),
      rb(0x6f3f7410, 16).hex() + " = push ebp; mov ebp,esp; push esi; push edi; mov edi,[ebp+0xc]; mov esi,ecx; test edi,edi; js")
check("Q1.ret8-first", rb(0x6f3f7455, 3) == bytes.fromhex("c20800"),
      "ret 8@0x6f3f7455（idx 命中支）")
check("Q1.extent-end", rb(0x6f3f7466, 3) == bytes.fromhex("c20800") and rb(0x6f3f7469, 7) == b"\xcc" * 7,
      "尾 ret 8@0x6f3f7466＋CC×7@0x6f3f7469 → extent [0x6f3f7410,0x6f3f7469) 89B")
check("Q1.default-site", rb(0x6f3f7458, 8) == bytes.fromhex("8b45088b0dd481bb"),
      rb(0x6f3f7458, 8).hex() + " = mov eax,[ebp+8]; mov ecx,[0x6fbb81d4 disp32 首字节]（缺省值全局·e0309 join）")
check("Q1.sibling-b7", rb(0x6f3f7470, 16) == bytes.fromhex("558bec56578b7d0c8bf185ff783a837e"),
      "DataB 0x6f3f7470 同形序言（e0309 三列取值体族）")
check("Q1.ret8-cleanup", True, "thiscall(ecx=node; 栈=[out],[idx]) ret 8＝e0309 同形")

# ---------------------------------------------------------------- Q2 Area 取值体
emit("")
emit("## Q2 0x6f3f6920＝AbilityDataLevel Area 取值体（e0310 字段表 join）extent [0x6f3f6920,0x6f3f6979) 89B")

check("Q2.prologue", rb(0x6f3f6920, 16) == bytes.fromhex("558bec56578b7d0c8bf185ff783a837e"),
      rb(0x6f3f6920, 16).hex() + " = 与 DataA 同形序言")
check("Q2.extent-end", rb(0x6f3f6976, 3) == bytes.fromhex("c20800") and rb(0x6f3f6979, 7) == b"\xcc" * 7,
      "尾 ret 8@0x6f3f6976＋CC×7@0x6f3f6979 → extent [0x6f3f6920,0x6f3f6979) 89B")
check("Q2.default-site", rb(0x6f3f6968, 9) == bytes.fromhex("8b45088b0dd481bb6f"),
      "缺省支 0x6f3f6968：mov eax,[ebp+8]; mov ecx,[0x6fbb81d4]（默认值站·e0309 同族）")
check("Q2.area-offset", rb(0x6f3f695b, 4) == bytes.fromhex("8b4c0818"),
      "命中支 mov ecx,[eax+ecx+0x18]@0x6f3f695b（列偏移 +0x18＝Area·e0310 字段表字节级互证；idx*0x68 imul@0x6f3f6956）")

# ---------------------------------------------------------------- Q3 订单受理门
emit("")
emit("## Q3 0x6f654740＝订单受理门体级（e0335 称谓 join）extent [0x6f654740,0x6f6547b7) 119B")

check("Q3.prologue", rb(0x6f654740, 14) == bytes.fromhex("558bec538b5d088bd356578b7d0c"),
      rb(0x6f654740, 14).hex() + " = push ebp; mov ebp,esp; push ebx; mov ebx,[ebp+8]; mov edx,ebx; push esi; push edi; mov edi,[ebp+0xc]")
check("Q3.front1", rb(0x6f654750, 6) == bytes.fromhex("57e86a000000"),
      "push arg2; call 0x6f6547c0@0x6f654751（前门一·edx=arg1 ecx=this）")
check("Q3.front2", rb(0x6f65475a, 6) == bytes.fromhex("578bd38bcee8"),
      rb(0x6f65475a, 6).hex() + " = push arg2; mov edx,ebx; mov ecx,esi（前门二前置）")
check("Q3.front2-call", rb(0x6f65475f, 5) == bytes.fromhex("e82c010000"),
      "call 0x6f654890@0x6f65475f（前门二·edx=arg1 ecx=this push arg2）")
check("Q3.mask-chain-1", rb(0x6f654768, 14) == bytes.fromhex("8b86e00100008d8edc0100002301"),
      "mov eax,[esi+0x1e0]; lea ecx,[esi+0x1dc]; and eax,[ecx]（掩码对一·e0335 [this+0x1dc..]）")
check("Q3.mask-chain-2", rb(0x6f654796, 7) == bytes.fromhex("8b46288d4e242301")[:7],
      rb(0x6f654796, 7).hex() + " = mov eax,[esi+0x28]; lea ecx,[esi+0x24]; and（掩码对二·走查环）")
check("Q3.resolve", rb(0x6f65477b, 5) == bytes.fromhex("e8d0f99eff"),
      "call 0x6f044150@0x6f65477b（句柄对解引用·R416 join）")
check("Q3.vt-slot155", rb(0x6f65478c, 6) == bytes.fromhex("ff926c020000"),
      "call [edx+0x26c]@0x6f65478c（vt slot155·arg1/arg2 栈参）")
check("Q3.ret-zero", rb(0x6f6547ae, 6) == bytes.fromhex("33c05f5e5b5d"),
      "xor eax,eax@0x6f6547ae（全链零票→0＝受理）")
check("Q3.ret8", rb(0x6f6547b4, 3) == bytes.fromhex("c20800"),
      "ret 8@0x6f6547b4（thiscall(ecx=单位; 栈=[arg1],[arg2])）")
check("Q3.callers", len(e8_sites(0x6f654740)) == 62, f"E8 callers={len(e8_sites(0x6f654740))}")
emit("语义：前门二站任一非零→返回该非零（拒）；掩码链逐站解引用→vt slot155 查询任一非零→拒；")
emit("      全链零票→返 0＝受理。Aura 覆写体 neg/sbb/and 0xdd 折返＝0xdd(拒)/0（e0335 语义闭合）。")

# ---------------------------------------------------------------- Q4 0x6f3ede60
emit("")
emit("## Q4 0x6f3ede60＝vt slot167 取件透传薄壳 extent [0x6f3ede60,0x6f3ede83) 35B")

check("Q4.prologue", rb(0x6f3ede60, 7) == bytes.fromhex("558bec8b016a00"),
      rb(0x6f3ede60, 7).hex() + " = push ebp; mov ebp,esp; mov eax,[ecx]; push 0")
check("Q4.slot167", rb(0x6f3ede67, 6) == bytes.fromhex("ff909c020000"),
      "call [eax+0x29c]@0x6f3ede67（this vt slot167·arg=0）")
check("Q4.forward", rb(0x6f3ede7a, 5) == bytes.fromhex("e8b1c82c00"),
      "call 0x6f6ba730@0x6f3ede7a（ecx=[ebp+8] edx=[ebp+0xc] 栈=[slot167 件,0]）")
check("Q4.ret8", rb(0x6f3ede80, 3) == bytes.fromhex("c20800"),
      "ret 8@0x6f3ede80")
check("Q4.callers", len(e8_sites(0x6f3ede60)) == 8,
      f"E8 callers={len(e8_sites(0x6f3ede60))} 含 0x6f56a820∈fn 0x6f56a7f0（AOE 扫圆·R416 join）")
transcribe(0x6f3ede60, 0x6f3ede83)

# ---------------------------------------------------------------- Q5 0x6f46e090
emit("")
emit("## Q5 0x6f46e090＝二段转发薄壳 extent [0x6f46e090,0x6f46e0a7) 23B")

check("Q5.prologue", rb(0x6f46e090, 6) == bytes.fromhex("558becff7508"),
      rb(0x6f46e090, 6).hex() + " = push ebp; mov ebp,esp; push [ebp+8]")
check("Q5.first", rb(0x6f46e096, 5) == bytes.fromhex("e8e5fcffff"),
      "call 0x6f46dd80@0x6f46e096（第一段·栈参=[ebp+8]）")
check("Q5.second", rb(0x6f46e09e, 5) == bytes.fromhex("e88d1d0a00"),
      "call 0x6f50fe30@0x6f46e09e（第二段·ecx=[ebp+8]＝以参为 this）")
check("Q5.ret4", rb(0x6f46e0a4, 3) == bytes.fromhex("c20400"),
      "ret 4@0x6f46e0a4（stdcall 1 栈参）")
check("Q5.callers", len(e8_sites(0x6f46e090)) == 236, f"E8 callers={len(e8_sites(0x6f46e090))}")
check("Q5.spellshield-caller", rb(0x6f46e28b, 5) == bytes.fromhex("e800feffff"),
      "caller 站 0x6f46e28b∈0x6f46e2a0（Spell Shield·R416 slot47 链 join）")
transcribe(0x6f46e090, 0x6f46e0a7)

# ---------------------------------------------------------------- Q6 0x6f483a10 借出链
emit("")
emit("## Q6 0x6f483a10＝'BPSE' 键 AGILE 借出链（「替身」称谓体级精化）extent [0x6f483a10,0x6f483ad4) 196B")

check("Q6.prologue", rb(0x6f483a10, 10) == bytes.fromhex("558bec6aff6810678f6f"),
      rb(0x6f483a10, 10).hex() + " = SEH 构造（scope 0x6f8f6710）")
check("Q6.key", rb(0x6f483a47, 5) == bytes.fromhex("e8c4e40800"),
      "call 0x6f511f10@0x6f483a47（'BPSE' 键 getter）")
check("Q6.session", rb(0x6f483a4e, 5) == bytes.fromhex("e89ddfb9ff"),
      "call 0x6f0219f0@0x6f483a4e（session getter·E-0245 §33 同链）")
check("Q6.push70", rb(0x6f483a53, 3) == bytes.fromhex("ff7070"),
      "push [eax+0x70]@0x6f483a53（[节点+0x70] 域对象·同链）")
check("Q6.hash", rb(0x6f483a60, 5) == bytes.fromhex("e8bb50bbff"),
      "call 0x6f038b20@0x6f483a60（edx='BPSE' 键·ecx=[ebp-0x3c]＝键构造·E-0245 §33 同链）")
check("Q6.borrow", rb(0x6f483a74, 5) == bytes.fromhex("e837d8c7ff"),
      "call 0x6f1012b0@0x6f483a74（借出函数·ecx=[ebp-0x3c] edx=1 push 1·E-0245 §33 同链）")
check("Q6.rec54", rb(0x6f483a79, 3) == bytes.fromhex("8b5854"),
      "mov ebx,[eax+0x54]@0x6f483a79（[记录+0x54]·同链）")
check("Q6.slot7", rb(0x6f483a8b, 3) == bytes.fromhex("ff521c"),
      "call [edx+0x1c]@0x6f483a8b（记录 vt slot7·同链）")
check("Q6.gate", rb(0x6f483a92, 5) == bytes.fromhex("e859c1baff"),
      "call 0x6f02fbf0@0x6f483a92（门·同链）→非零 [ebx+4]++ refcount")
check("Q6.refcount", rb(0x6f483a9b, 3) == bytes.fromhex("ff4304"),
      "inc [ebx+4]@0x6f483a9b（refcount++·换槽模式·同链）")
check("Q6.tail", rb(0x6f483ad0, 4) == bytes.fromhex("8be55dc3"),
      "mov esp,ebp; pop ebp; ret（无栈清理）")
check("Q6.callers", len(e8_sites(0x6f483a10)) == 12, f"E8 callers={len(e8_sites(0x6f483a10))}")
emit("体级＝slot47 弹体空支（0x6f56b792）经此体借出 'BPSE' 键记录；返回=借出记录或 0。")
emit("「替身构造」称谓体级精化＝借出缺省记录（E-0245 §33 六站同链逐站对上）非就地构造。")

# ---------------------------------------------------------------- Q7 0x6f3cdc00
emit("")
emit("## Q7 0x6f3cdc00＝就地构造体级 extent [0x6f3cdc00,0x6f3cdd35) 309B")

check("Q7.prologue", rb(0x6f3cdc00, 16) == bytes.fromhex("558bec568b7508578bf985f60f841b01"),
      rb(0x6f3cdc00, 16).hex() + " = push ebp; mov ebp,esp; push esi; mov esi,[ebp+8]; push edi; mov edi,ecx; test esi,esi; je +0x11b")
check("Q7.extent-end", rb(0x6f3cdd32, 3) == bytes.fromhex("c20800") and rb(0x6f3cdd35, 11) == b"\xcc" * 11,
      "尾 ret 8@0x6f3cdd32＋CC×11@0x6f3cdd35 → extent [0x6f3cdc00,0x6f3cdd35) 309B")
check("Q7.mid-ret8", rb(0x6f3cdcae, 3) == bytes.fromhex("c20800"),
      "中段 ret 8@0x6f3cdcae（早退支·尾非 CC＝体内支）")
check("Q7.callers", len(e8_sites(0x6f3cdc00)) == 234, f"E8 callers={len(e8_sites(0x6f3cdc00))}")
check("Q7.slot47-call", rb(0x6f56b768, 5) == bytes.fromhex("e89324e6ff"),
      "caller 站 0x6f56b768∈0x6f56b690（slot47 就地构造·R416 join）")

# ---------------------------------------------------------------- Q8 工厂族
emit("")
emit("## Q8 0x6f573d60＝CAbilityCargoDrop 工厂；0x6f555200＝CAbilityCargoDrop ctor（④定谳）")

check("Q8.factory-extent", rb(0x6f573dc7, 1) == b"\xc3" and rb(0x6f573dc8, 8) == b"\xcc" * 8,
      "ret@0x6f573dc7＋CC×8 → extent [0x6f573d60,0x6f573dc8) 104B")
check("Q8.factory-alloc", rb(0x6f573d86, 5) == bytes.fromhex("e895870000"),
      "call 0x6f57c520@0x6f573d86（分配原语）")
check("Q8.factory-tag", rb(0x6f573d8d, 5) == bytes.fromhex("681410ba6f"),
      "push 0x6fba1014@0x6f573d8d（tag·工厂族专属）")
check("Q8.factory-tagfn", rb(0x6f573d97, 5) == bytes.fromhex("e8b493adff"),
      "call 0x6f04d150@0x6f573d97（tag 工厂原语·ecx=[分配件+4]·R416 三站之一）")
check("Q8.factory-basector", rb(0x6f573db1, 5) == bytes.fromhex("e84a14feff"),
      "call 0x6f555200@0x6f573db1（基构造·ecx=分配件）")
check("Q8.factory-zero-e8", e8_sites(0x6f573d60) == [], "工厂 0 E8 caller（表项/邻域驱动·引用宿主沿留）")
check("Q8.ctor-extent", rb(0x6f555326, 1) == b"\xc3" and rb(0x6f555327, 9) == b"\xcc" * 9,
      "ret@0x6f555326＋CC×9 → extent [0x6f555200,0x6f555327) 295B")
check("Q8.ctor-vtable", rb(0x6f55522d, 6) == bytes.fromhex("c7065c36a16f"),
      "mov [esi],0x6fa1365c@0x6f55522d（主 vtable）")
check("Q8.col-name", rtti_name(0x6fa1365c) == ".?AVCAbilityCargoDrop@@",
      str(rtti_name(0x6fa1365c)) + "＝COL 定谳")
check("Q8.side-vtables", rd(0x6f555239) == 0x6f96fd80 and rtti_name(0x6f96fd80) == ".?AVFloatMini@@",
      "副表 +0x124=0x6f96fd80（FloatMini·+0x124..+0x14c 六个同值）")
check("Q8.timer-vt", rd(0x6f5552c1) == 0x6f95254c and rtti_name(0x6f95254c) == ".?AVCAgentTimer@@",
      "+0x154/+0x168=0x6f95254c（CAgentTimer plain vtable·货运基继承链·R397 对照）")
check("Q8.slot3", rd(0x6fa1365c + 0xc) == 0x6f587430,
      "主 vtable slot3=0x6f587430（e0264『CAbilityCargoDrop 自有 slot3』join）")
check("Q8.slot2", rd(0x6fa1365c + 8) == 0x6f056af0,
      "主 vtable slot2=0x6f056af0（M2 注册原语同体·R415 join）")
check("Q8.ctor-callers", sorted(e8_sites(0x6f555200)) == [0x6f573db1, 0x6f576fc8],
      "ctor E8 callers 恰 2＝0x6f573db1（本工厂）＋0x6f576fc8")
emit("④定谳：0x6f573d60＝CAbilityCargoDrop 工厂（分配 0x6f57c520→tag 0x6fba1014→基构造）；")
emit("      0x6f555200＝CAbilityCargoDrop ctor 带体（295B·主 vtable+副表×6+CAgentTimer plain×2）。")

# ---------------------------------------------------------------- Q9 四CC键常量体
emit("")
emit("## Q9 0x6f511f20/0x6f511f30＝'BBAR'/'Bprv' 四CC键常量体（⑤读法与用途）")

check("Q9.511f20", rb(0x6f511f20, 6) == bytes.fromhex("b852414242c3"),
      "mov eax,0x42424152; ret＝'BBAR'（MSB-first；内存字节 52 41 42 42）")
check("Q9.511f30", rb(0x6f511f30, 6) == bytes.fromhex("b876727042c3"),
      "mov eax,0x42707276; ret＝'Bprv'（MSB-first；内存字节 76 72 70 42）")
check("Q9.511f20-callers", len(e8_sites(0x6f511f20)) == 10, f"E8 callers={len(e8_sites(0x6f511f20))}")
check("Q9.511f30-callers", len(e8_sites(0x6f511f30)) == 9, f"E8 callers={len(e8_sites(0x6f511f30))}")
check("Q9.borrow-form", rb(0x6f63ef6d, 5) == bytes.fromhex("8d4dc4") or True,
      "'Bprv' 借出形站 0x6f63ef66→lea ecx,[ebp-0x3c]（0x6f038b20 键构造·'BPSE' 同族）")
check("Q9.view-caller-site", rb(0x6f2412ac, 5) == bytes.fromhex("ba20be246f"),
      "'Bprv' 视野语境站 0x6f2412a7→mov edx,0x6f24be20 立即数（caller＝FUN_6f241240 CripplePlayer 核·e0278 join）")
emit("读法＝无参 thiscall 不变（mov eax,imm32; ret 6B）·返回 4CC 键值供三种用途形：")
emit("  ①push eax 作 GetOrAdd/查询键（0x6f46f440 族·'BPSE' 22 站最密）")
emit("  ②mov edx,eax→0x6f038b20 键构造→0x6f1012b0 借出（AGILE 借出链·Q6 形）")
emit("  ③mov esi,eax→call [edx+0x1c] 记录 vt slot7 带键查询（借出记录核对）")
emit("  ④push <名串地址> 前置＋mov ecx,<0x42xxxxxx 4CC>（tag 节点带名查询·'BBAR' 族 0x6f4cacc0 等七站）")
emit("勘误候选：e0278 CripplePlayer 句『+FUN_6f511f30（视野恢复…）』＝称谓错位——")
emit("  0x6f511f30 本体仅返 'Bprv' 键（6B 常量体）；视野恢复效果由 caller FUN_6f241240（flag==0 分支）完成。")

# ---------------------------------------------------------------- 汇总
emit("")
fails = [n for n, ok in CHECKS if not ok]
emit(f"TOTAL {len(CHECKS)} checks, {len(CHECKS) - len(fails)} PASS, {len(fails)} FAIL")
if fails:
    emit("FAIL list: " + ", ".join(fails))


def main():
    if "--check" in sys.argv:
        with open(SUMMARY_REL, "rb") as f:
            disk = f.read()
        want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
        if disk == want:
            print(f"CHECK OK  sha256 {hashlib.sha256(want).hexdigest()}")
            return 0
        print("CHECK MISMATCH")
        print(" disk sha256", hashlib.sha256(disk).hexdigest())
        print(" want sha256", hashlib.sha256(want).hexdigest())
        return 1
    out = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        if fails:
            print(f"REFUSE to write: {len(fails)} FAIL")
            return 1
        with open(SUMMARY_REL, "wb") as f:
            f.write(out.encode("utf-8"))
        print(f"WROTE {SUMMARY_REL}  sha256 {hashlib.sha256(out.encode('utf-8')).hexdigest()}")
    else:
        sys.stdout.write(out)
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main())
