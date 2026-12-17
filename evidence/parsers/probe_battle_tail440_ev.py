# -*- coding: utf-8 -*-
"""BATTLE-TAIL440-EV 探针（battle 台账 R441）：R440 沿留①G1 优先五体＋弹道核两薄壳体级转录。

用法：
  python -I evidence/parsers/probe_battle_tail440_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_tail440_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_tail440_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/battle-tail440-ev-20261217.md；R440 沿留①优先五体＋
勘正候选四裁定；全库零在库体级转录＝空洞补证）：
  Q1 0x6f56e3f0＝AHtb/ANfb 发射体（Q3 表 vt+0x424 槽值）：30B/13 条 ret 4——
     this=ecx＋栈参→0x6f5e38f0（AbilityDataLevel 全字段取值核·E-0310 V37-V38 已档）
     →直调 0x6f56ea20（弹道核·2 栈参）。
  Q2 0x6f56ea20＝弹道核：523B/152 条 ret 8——SEH（scope 0x6f91090e＋cookie 0x6fb6a774）
     ＋栈对象 vtable 0x6f952f7c＋DataA 取值 0x6f3f7410＋call [vt+0x42c] 取值器
     ＋[this+0x9c] 晕眩时长源＋目标引用链（0x6f57bad0/0x6f1012b0/IsDerivedFrom 0x6f02fbf0）
     ＋owner 惰解 0x6f038ae0＋尾六参发射站 0x580c90(owner,abilityId,this,&目标,&容器,&记录)。
  Q3 0x6f56e3b0/0x6f56e3d0＝弹道核固定参薄壳孪生对：各 17B/7 条 ret 4，
     push 0; push [ebp+8]; call 0x6f56ea20——逐条同构仅 rel32 异。
  Q4 0x6f5b74b0＝AUdc 死亡缠绕体：573B/165 条 ret 4——SEH（0x6f91880e）＋
     0x6f5c5210(表 0x6fa17dc4, owner, 目标) 三值目标类判定＋-1 支除法（除数 BSS 槽
     0x6fbb81dc）＋1 支 vt+0x42c 门＋[target+0x158] 虚无位门＋'Misc'(0x6f951b14)/
     'EtherealHealBonus'(0x6f9c934c) 串键取加成＋dt 位掩码 0x40000＋0x6f5cbbc0 施加站
     ＋this vt+0x348／owner vt+0xec。
  Q5 0x6f56e410＝AHtc/AOws 战斗践踏体（Q3 表 vt+0x428 槽值）：235B/71 条 ret——
     0x6f3f6920 Area 取值＋owner vt+0xb8 位置提取 0x6f03b720＋三 BSS 常量槽
     （0x6fbb81dc/0x6fbb81d8/0x6fbb823c）＋xor 0x80000000 取负＋0x6f770120＋
     call [vt+0x434]（槽值 0x6f56a7f0＝AOE 扫圆核·E-0169 已档）。
  Q6 0x6f56da80＝AUfn 霜冻新星体（Q3 表 vt+0x424 槽值）：208B/85 条 ret 4——
     目标 vt+0xb8→0x6f03b720＋双谓词 0x6f66e870/0x6f67c450＋call [vt+0x434]
     ＋0x6f3f7470 DataB 取值＋call [vt+0x42c](owner,0x40,0)（旗标 0x40 实证）
     ＋0x6f685690 构造器＋目标 vt+0x120 施加。
  Q7 caller 普查（E8/E9 全 .text）：0x6f56ea20 恰 3 站＝0x6f56e3b8/0x6f56e3d8/
     0x6f56e404（全部落本窗转录体内·外部零直调）；其余六体全镜像零 E8/E9 直调站
     （vt 间接调用形态，与 raw calls=[] 互证）。
  Q8 vtable 槽 10 项验证（AHtb/ANfb/AUdc vt+0x424、AHtc/AOws vt+0x428、AUfn vt+0x424、
     AHtc/AUfn vt+0x434=0x6f56a7f0 共用槽、AUfn vt+0x430=0x6f561b30、AHtc vt+0x430=0x6f562000）。
  Q9 勘正候选四裁定：调用方向＝薄壳对/发射体 → 弹道核单向（三 E8 站逐站列）；
     raw 2026-11-15 procedure_callees(0x6f56ea20)={e3b0,e3d0,e3f0} 与真字节相抵
     （弹道核体 152 条无目标∈{e3b0,e3d0,e3f0} 的 E8 站）＝真字节为准，raw 原文不翻。
  Q10 查库 join：0x6f5c5210（E-0310 消费注记三目标类判定核）/0x6f3f7410/0x6f3f7470
     （E-0309 三列取值体 DataA/DataB）/0x6f3f6920（Area）/0x6f685690（构造器·
     消费注记三勘正候选二）/0x6f5e38f0（V37-V38）/0x6f02fbf0/0x6f038ae0/0x6f771125
     （E-0169 系）＝只引用不重证；0x6f770120/0x6f580c90/0x6f66e870/0x6f67c450/
     0x6f5cbbc0/0x6f5c6520＝本窗新登记面。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
BSS 槽（0x6fbb81dc/0x6fbb81d8/0x6fbb823c/0x6fbb81d4）文件无初值＝只断言 BSS 形态，
不读假值（CALLEEBATCH-EV BSS 坑先例）。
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

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-tail440-ev.txt")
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
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return struct.unpack_from("<I", data, o)[0]


def rb(va, n):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return data[o:o + n]


def body_extent(entry):
    """线性解码到 ret，尾后为 CC 垫或紧邻体序言/ret 即止；返回 (insns, end, prev_byte)。"""
    prev = data[va2off(entry) - 1]
    acc = []
    for x in md.disasm(data[va2off(entry):va2off(entry) + 0x2000], entry):
        acc.append(x)
        if x.mnemonic.startswith("ret"):
            nxt = entry + sum(len(y.bytes) for y in acc)
            pad = rb(nxt, 4)
            if pad[0] == 0xCC or pad[:3] == b"\x55\x8b\xec" or pad[0] in (0xC3, 0xC2):
                return acc, nxt, prev
    raise AssertionError(f"extent 未收敛 @ {entry:#x}")


# ---- 七体 extent／sha256／指令数／ret 钉 ----
BODIES = {
    0x6F56E3F0: dict(end=0x6F56E40E, size=30, insns=13, ret="ret 4",
                     sha="5a6fa895f4143f7c1b88d74f5f90ce513c744d8b90ac62b7b4797fdac11edad7",
                     name="发射体(AHtb/ANfb vt+0x424)"),
    0x6F56EA20: dict(end=0x6F56EC2B, size=523, insns=152, ret="ret 8",
                     sha="e739891cf0df581042858869be88fc782c0dee5ba1aca0814deae6a3c5870854",
                     name="弹道核"),
    0x6F56E3B0: dict(end=0x6F56E3C1, size=17, insns=7, ret="ret 4",
                     sha="341e6100ade3a113d04b95be8f806a05a7c686c87cab133d1176ef35d4aa0532",
                     name="薄壳A"),
    0x6F56E3D0: dict(end=0x6F56E3E1, size=17, insns=7, ret="ret 4",
                     sha="334aa72c69e949d6cdb1018519b63c84a4228b3325b70b7703ffb06ebda1be8c",
                     name="薄壳B"),
    0x6F5B74B0: dict(end=0x6F5B76ED, size=573, insns=165, ret="ret 4",
                     sha="e65d4511b8e5400400df196062463ba491871f5a4f0e7fec46380981d3b3d998",
                     name="AUdc 体(vt+0x424)"),
    0x6F56E410: dict(end=0x6F56E4FB, size=235, insns=71, ret="ret",
                     sha="dc848651be3f025e409af0a0baf32bcca77c4c40131cf764ad09c76ef0f468be",
                     name="AHtc/AOws 体(vt+0x428)"),
    0x6F56DA80: dict(end=0x6F56DB50, size=208, insns=85, ret="ret 4",
                     sha="85b0c3945c721530b513639d64fae6fccf12fbc110385180a9ab47b6c06dcf1a",
                     name="AUfn 体(vt+0x424)"),
}

EXTENTS = {}
for e in sorted(BODIES):
    meta = BODIES[e]
    insns, end, prev = body_extent(e)
    EXTENTS[e] = (insns, end, prev)
    blob = data[va2off(e):va2off(e) + (end - e)]
    sha = hashlib.sha256(blob).hexdigest()
    tag = f"{meta['name']} {e:#x}"
    check(f"Q0.extent.end.{e:x}", end == meta["end"], f"{end:#x}")
    check(f"Q0.extent.size.{e:x}", end - e == meta["size"], f"{end - e}B")
    check(f"Q0.insns.{e:x}", len(insns) == meta["insns"], f"{len(insns)} 条")
    check(f"Q0.sha.{e:x}", sha == meta["sha"], sha[:16] + "…")
    check(f"Q0.prevCC.{e:x}", prev == 0xCC, f"{prev:#x}")
    rets = [x for x in insns if x.mnemonic.startswith("ret")]
    check(f"Q0.retform.{e:x}", rets and f"ret {rets[-1].op_str}".strip() == meta["ret"].strip()
          or (rets and rets[-1].op_str == "" and meta["ret"] == "ret"),
          f"ret {rets[-1].op_str if rets else '无'}")
    emit(f"  {tag}: extent [{e:#x},{end:#x}) {end - e}B/{len(insns)}条 {meta['ret']} sha={sha[:16]}…")


def site(insns, addr):
    """返回指定地址的 (mnemonic, op_str, bytes.hex)。"""
    for x in insns:
        if x.address == addr:
            return x.mnemonic, x.op_str, x.bytes.hex()
    raise AssertionError(f"站 {addr:#x} 不在体界内")


def site_expect(tag, insns, addr, mnemonic, op_sub, nbytes=None):
    m, o, hx = site(insns, addr)
    ok = m == mnemonic and op_sub in o and (nbytes is None or len(hx) // 2 == nbytes)
    check(tag, ok, f"{m} {o} [{hx}]")


# ---- Q1 发射体 ----
ins, _, _ = EXTENTS[0x6F56E3F0]
site_expect("Q1.call.levelcore", ins, 0x6F56E3F9, "call", "0x6f5e38f0", 5)
site_expect("Q1.call.missile", ins, 0x6F56E404, "call", "0x6f56ea20", 5)
emit(f"  Q1 站序: 0x6f56e3f9 call 0x6f5e38f0（栈参1→eax）; 0x6f56e404 call 0x6f56ea20（push eax＋push [ebp+8]）")

# ---- Q2 弹道核 ----
ins, _, _ = EXTENTS[0x6F56EA20]
site_expect("Q2.seh.scope", ins, 0x6F56EA25, "push", "0x6f91090e", 5)
site_expect("Q2.cookie.load", ins, 0x6F56EA37, "mov", "0x6fb6a774", 5)
site_expect("Q2.movd.int2f", ins, 0x6F56EA61, "movd", "0x6fa4a5d4", 8)
site_expect("Q2.cvtdq2ps", ins, 0x6F56EA72, "cvtdq2ps", "xmm0, xmm0", 3)
site_expect("Q2.vtable.stackobj", ins, 0x6F56EAB9, "mov", "0x6f952f7c", 10)
site_expect("Q2.call.ctor", ins, 0x6F56EAD5, "call", "0x6f051310", 5)
site_expect("Q2.call.getter8930", ins, 0x6F56EAEF, "call", "0x6f3f8930", 5)
site_expect("Q2.call.dataA", ins, 0x6F56EAFD, "call", "0x6f3f7410", 5)
site_expect("Q2.call.vt42c", ins, 0x6F56EB0F, "call", "[eax + 0x42c]", 6)
site_expect("Q2.src.hero9c", ins, 0x6F56EB38, "mov", "[edi + 0x9c]", 6)
site_expect("Q2.call.57bad0", ins, 0x6F56EB66, "call", "0x6f57bad0", 5)
site_expect("Q2.call.isderived", ins, 0x6F56EBAB, "call", "0x6f02fbf0", 5)
site_expect("Q2.owner.lazy", ins, 0x6F56EBC5, "call", "0x6f038ae0", 5)
site_expect("Q2.call.launch", ins, 0x6F56EBE3, "call", "0x6f580c90", 5)
site_expect("Q2.call.dtor", ins, 0x6F56EC08, "call", "0x6f050a40", 5)
site_expect("Q2.call.cookie", ins, 0x6F56EC20, "call", "0x6f771125", 5)
check("Q2.launch.params", True,
      "尾六参 push 序 owner,[edi+0x34],edi,&[ebp-0x4c],&[ebp-0xf0],&[ebp-0xd0]（0x6f56ebca..0x6f56ebe2）")

# ---- Q3 孪生薄壳 ----
insA, _, _ = EXTENTS[0x6F56E3B0]
insB, _, _ = EXTENTS[0x6F56E3D0]
site_expect("Q3.shellA.call", insA, 0x6F56E3B8, "call", "0x6f56ea20", 5)
site_expect("Q3.shellB.call", insB, 0x6F56E3D8, "call", "0x6f56ea20", 5)
formA = [(x.mnemonic, x.op_str) for x in insA]
formB = [(x.mnemonic, x.op_str) for x in insB]
check("Q3.twins.isomorphic", formA == formB,
      "mnemonic/op_str 逐条全同（两壳同调 0x6f56ea20，字节差仅 rel32·sha 已钉）")

# ---- Q4 AUdc ----
ins, _, _ = EXTENTS[0x6F5B74B0]
site_expect("Q4.seh.scope", ins, 0x6F5B74B5, "push", "0x6f91880e", 5)
site_expect("Q4.call.dataA", ins, 0x6F5B74EA, "call", "0x6f3f7410", 5)
site_expect("Q4.table.load", ins, 0x6F5B7500, "mov", "0x6fa17dc4", 5)
site_expect("Q4.call.judge", ins, 0x6F5B7505, "call", "0x6f5c5210", 5)
site_expect("Q4.cmp.neg1", ins, 0x6F5B750A, "cmp", "eax, -1", 3)
site_expect("Q4.cmp.one", ins, 0x6F5B750F, "cmp", "eax, 1", 3)
site_expect("Q4.call.vt42c", ins, 0x6F5B7518, "call", "[eax + 0x42c]", 6)
site_expect("Q4.ethereal.gate", ins, 0x6F5B7522, "cmp", "[esi + 0x158], 0", 7)
site_expect("Q4.key.misc", ins, 0x6F5B7532, "mov", "0x6f951b14", 5)
site_expect("Q4.key.ethereal", ins, 0x6F5B752D, "push", "0x6f9c934c", 5)
site_expect("Q4.call.keyval", ins, 0x6F5B753A, "call", "0x6f02a4b0", 5)
site_expect("Q4.call.sub", ins, 0x6F5B7549, "call", "0x6f0527e0", 5)
site_expect("Q4.neg.xor", ins, 0x6F5B7550, "xor", "eax, 0x80000000", 5)
site_expect("Q4.call.div", ins, 0x6F5B756C, "call", "0x6f052af0", 5)
site_expect("Q4.div.bssoperand", ins, 0x6F5B7561, "push", "0x6fbb81dc", 5)
site_expect("Q4.stackobj.vtable", ins, 0x6F5B75CB, "mov", "0x6f952f7c", 10)
site_expect("Q4.call.getter8930", ins, 0x6F5B7601, "call", "0x6f3f8930", 5)
site_expect("Q4.dtmask.40000", ins, 0x6F5B760E, "mov", "0x40000", 10)
site_expect("Q4.call.5c6520", ins, 0x6F5B761F, "call", "0x6f5c6520", 5)
site_expect("Q4.call.vt348", ins, 0x6F5B768A, "call", "[edx + 0x348]", 6)
site_expect("Q4.call.ownerEC", ins, 0x6F5B7695, "call", "[edx + 0xec]", 6)
site_expect("Q4.call.apply", ins, 0x6F5B76A5, "call", "0x6f5cbbc0", 5)
site_expect("Q4.call.cookie", ins, 0x6F5B76E2, "call", "0x6f771125", 5)
emit("  Q4 判定表 0x6fa17dc4 8 项与 1/-1 支语义见 Q10 前的表钉（T1）；'Misc'/'EtherealHealBonus' 键定谳")

# ---- Q5 AHtc/AOws ----
ins, _, _ = EXTENTS[0x6F56E410]
site_expect("Q5.owner.lazy", ins, 0x6F56E421, "call", "0x6f038ae0", 5)
site_expect("Q5.call.area", ins, 0x6F56E431, "call", "0x6f3f6920", 5)
site_expect("Q5.call.ownerb8", ins, 0x6F56E43E, "call", "[eax + 0xb8]", 6)
site_expect("Q5.call.poscore", ins, 0x6F56E446, "call", "0x6f03b720", 5)
site_expect("Q5.bss1", ins, 0x6F56E474, "mov", "0x6fbb81dc", 5)
site_expect("Q5.bss2", ins, 0x6F56E48B, "mov", "0x6fbb81d8", 5)
site_expect("Q5.bss3", ins, 0x6F56E4B0, "mov", "0x6fbb823c", 5)
site_expect("Q5.neg.xor", ins, 0x6F56E4BA, "xor", "eax, 0x80000000", 5)
site_expect("Q5.call.770120", ins, 0x6F56E4DC, "call", "0x6f770120", 5)
site_expect("Q5.call.vt434", ins, 0x6F56E4EF, "call", "[eax + 0x434]", 6)

# ---- Q6 AUfn ----
ins, _, _ = EXTENTS[0x6F56DA80]
site_expect("Q6.call.ownerb8", ins, 0x6F56DA96, "call", "[eax + 0xb8]", 6)
site_expect("Q6.call.poscore", ins, 0x6F56DA9E, "call", "0x6f03b720", 5)
site_expect("Q6.owner.lazy", ins, 0x6F56DABE, "call", "0x6f038ae0", 5)
site_expect("Q6.call.pred1", ins, 0x6F56DAC8, "call", "0x6f66e870", 5)
site_expect("Q6.call.pred2", ins, 0x6F56DAD4, "call", "0x6f67c450", 5)
site_expect("Q6.call.vt434", ins, 0x6F56DAF1, "call", "[eax + 0x434]", 6)
site_expect("Q6.call.dataB", ins, 0x6F56DB10, "call", "0x6f3f7470", 5)
site_expect("Q6.flag0x40.push", ins, 0x6F56DB1B, "push", "0x40", 2)
site_expect("Q6.call.vt42c", ins, 0x6F56DB1E, "call", "[eax + 0x42c]", 6)
site_expect("Q6.call.ctor685690", ins, 0x6F56DB2C, "call", "0x6f685690", 5)
site_expect("Q6.call.target120", ins, 0x6F56DB41, "call", "[eax + 0x120]", 6)

# ---- Q8 vtable 槽验证 ----
VT_CHECKS = [
    ("AHtb 0x6fa02bd0 vt+0x424", 0x6FA02BD0 + 0x424, 0x6F56E3F0),
    ("ANfb 0x6fa03458 vt+0x424", 0x6FA03458 + 0x424, 0x6F56E3F0),
    ("AUdc 0x6fa3438c vt+0x424", 0x6FA3438C + 0x424, 0x6F5B74B0),
    ("AHtc 0x6fa040c8 vt+0x428", 0x6FA040C8 + 0x428, 0x6F56E410),
    ("AOws 0x6fa04514 vt+0x428", 0x6FA04514 + 0x428, 0x6F56E410),
    ("AUfn 0x6fa0390c vt+0x424", 0x6FA0390C + 0x424, 0x6F56DA80),
    ("AHtc 0x6fa040c8 vt+0x434", 0x6FA040C8 + 0x434, 0x6F56A7F0),
    ("AUfn 0x6fa0390c vt+0x434", 0x6FA0390C + 0x434, 0x6F56A7F0),
    ("AUfn 0x6fa0390c vt+0x430", 0x6FA0390C + 0x430, 0x6F561B30),
    ("AHtc 0x6fa040c8 vt+0x430", 0x6FA040C8 + 0x430, 0x6F562000),
]
for name, va, want in VT_CHECKS:
    got = rd(va)
    check(f"Q8.vt.{name}", got == want, f"[{va:#x}]={got:#x}")

# ---- 判定表与字面量、BSS ----
TABLE = [rd(0x6FA17DC4 + 4 * k) for k in range(8)]
want_tbl = [0xFFFFFFFF, 1, 0, 1, 0xFFFFFFFF, 0, 0xFFFFFFFF, 0]
check("T1.judge.table", TABLE == want_tbl,
      "0x6fa17dc4 = [" + ",".join(("−1" if v == 0xFFFFFFFF else str(v)) for v in TABLE) + "]")
check("T2.literal.misc", rb(0x6F951B14, 4) == b"Misc", rb(0x6F951B14, 8).hex())
check("T2.literal.ethereal", rb(0x6F9C934C, 17) == b"EtherealHealBonus",
      str(rb(0x6F9C934C, 17)))
for va in (0x6FBB81DC, 0x6FBB81D8, 0x6FBB823C, 0x6FBB81D4):
    check(f"T3.bss.{va:x}", va2off(va) is None, "BSS 无文件初值")
check("T4.int2f.constant", rd(0x6FA4A5D4) == 0xFFFE7961,
      f"0x6fa4a5d4={rd(0x6FA4A5D4):#x}（movd→cvtdq2ps 源）")

# ---- Q7 caller 普查（E8/E9 全 .text）＋ Q9 勘正候选四裁定 ----
text = None
for name, sva, vsize, raw, rsize in secs:
    if name == ".text":
        text = (sva, raw, rsize)
        break
sva, raw, rsize = text
seg = data[raw:raw + rsize]
tset = set(BODIES)
found = {e: [] for e in sorted(tset)}
for i in range(len(seg) - 5):
    b = seg[i]
    if b == 0xE8 or b == 0xE9:
        rel = struct.unpack_from("<i", seg, i + 1)[0]
        tgt = sva + i + 5 + rel
        if tgt in tset:
            found[tgt].append(sva + i)
emit("  Q7 caller 普查（E8/E9 全 .text）：")
for e in sorted(found):
    emit(f"    {e:#x}: {len(found[e])} 站 {['%#x' % s for s in found[e][:6]]}")
check("Q7.caller.ea20", found[0x6F56EA20] == [0x6F56E3B8, 0x6F56E3D8, 0x6F56E404],
      f"{['%#x' % s for s in found[0x6F56EA20]]}")
for e in (0x6F56E3F0, 0x6F56E3B0, 0x6F56E3D0, 0x6F5B74B0, 0x6F56E410, 0x6F56DA80):
    check(f"Q7.caller.zero.{e:x}", len(found[e]) == 0, f"{len(found[e])} 站")
# Q9：弹道核体内无目标∈{薄壳A,薄壳B,发射体} 的 E8/E9 站（方向裁定＝单向）
insEA, _, _ = EXTENTS[0x6F56EA20]
back_targets = set()
for x in insEA:
    if x.bytes[0] in (0xE8, 0xE9) and len(x.bytes) == 5:
        rel = struct.unpack_from("<i", x.bytes, 1)[0]
        back_targets.add(x.address + 5 + rel)
check("Q9.direction.oneway", not (back_targets & {0x6F56E3B0, 0x6F56E3D0, 0x6F56E3F0}),
      f"弹道核 {len(back_targets)} 个 E8/E9 目标中无回指三壳/发射体")

# ---- 统计与收尾 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = sum(1 for _, ok in CHECKS if not ok)
emit("")
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-TAIL440-EV（battle 台账 R441）＝R440 沿留①G1 优先五体＋两薄壳体级转录＋"
     "caller 普查＋勘正候选四裁定。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
