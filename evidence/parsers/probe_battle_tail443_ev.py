# -*- coding: utf-8 -*-
"""BATTLE-TAIL443-EV 探针（battle 台账 R443）：R442 沿留①＝vt+0x430 三挂 Buff 体＋vt+0x42c 逐类取值器本体。

用法：
  python -I evidence/parsers/probe_battle_tail443_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_tail443_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_tail443_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/battle-tail440-ev-20261217.md R443 节；全库零在库体级转录＝空洞补证）：
  Q1 AHtc vt+0x430 0x6f562000（307B/118 条 ret 4）：IsHero 两路＋ucomiss [0x6fbb81d4]
     循环惯式＋DataC 0x6f3f74d0／DataD 0x6f3f7530 xor 取负（Q3 表「减速 DataC/DataD 取负」
     承载）＋ID 工厂 0x6f57b8f0→0x6f46f440 FindAbility→既有 call [vt+0x358]／新造
     0x6f54fb00→vt+0x324＋call [vt+0x354]→0x6f46e090 注册。
  Q2 AOws vt+0x430 0x6f561d10（258B/101 条 ret 4）：同构（ID 工厂 0x6f511f10·既有
     call [vt+0x360]·新造 0x6f483a10→call [vt+0x358]）。
  Q3 AUfn vt+0x430 0x6f561b30（229B/93 条 ret 4）：同构（ID 工厂 0x6f4b8db0·既有
     call [vt+0x360]·新造 0x6f483890→call [vt+0x35c]）＝与 R442 ablo_apply 0x6f49c530
     同构双形（ID 0x6f4b8cc0·命中 vt+0x358·新造 0x6f482d50→vt+0x35c）＝**四体四形
     槽位矩阵**：vt+0x354/0x358/0x35c/0x360＝能力施加四连槽族。
  Q4 vt+0x42c＝逐类常量旗取值器（微体群）：ANfb 0x6f56d490=0x100／AUfn 0x6f56d4a0=0x200／
     AHtb 0x6f56d4b0=0x8000／AHtc+AOws 共用 0x6f56d4c0=0x8000（与 AHtb 字节级同构）／
     AUdc 0x6f5dc650=1／AHhb 0x6f5dc660=1（同构）／AOcl 0x6f4bf1d0=xor eax,eax（0）／
     Ablo 0x6f4050e0＝唯一非微体（test [ecx+0x20],0x100000 门＋事件订阅 0xd01c2·
     0x6f043700(this+0x124, 0x6fb593a0, 0xd01c2, this, 0, 0)·新事件码）。
  Q5 vt+0x42c 槽值表 16 类＋**vtable 短界观察**：ANfb/AUdc/AEbl 三类 vtable 在部分
     槽位读到 RTTI 类名串（ANfb vt+0x430='CMis'、AUdc vt+0x430='CAbi'、AEbl
     vt+0x42c='CAbi'）＝越界形态（该类未实现该槽）；AHbz vt+0x42c=0x6f3dccc0＝
     CanCommitEffect（E-0310 vt+0x394 定谳值·继承基类槽）。
  Q6 caller 普查：11 体全镜像零 E8/E9 直调站（纯 vt 间接形）。
  Q7 新勘正候选⑤：Q3 表 AUfn 行「旗标 0x40」——AUfn vt+0x42c 微体不读栈参＝0x40
     参数被忽略；0x40 实落 0x6f685690 第 4 参 flags 位，dt 位掩码第 2 参＝vt+0x42c
     返值 0x200（AUdc dt 0x40000 直写内存对照）。
  Q8 查库 join：0x6f46f440（E-0310 FindAbility）/0x6f5e38f0（V37-V38）/0x6f3f74d0/
     0x6f3f7530（E-0309 DataC/DataD·DataD 族第四列 R442 已首钉）/0x6f038ae0/0x6f3cdc00/
     0x6f0529d0/0x6f3f7e30/0x6f3f78b0/0x6f46e090＝只引用不重证；0x6f57b8f0/0x6f511f10/
     0x6f4b8db0（与 R442 0x6f4b8cc0 差一位孪生）/0x6f54fb00/0x6f483a10/0x6f483890/
     0x6f043700/0x6fb593a0＝本窗新登记面。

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

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-tail443-ev.txt")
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
    prev = data[va2off(entry) - 1]
    acc = []
    for x in md.disasm(data[va2off(entry):va2off(entry) + 0x1000], entry):
        acc.append(x)
        if x.mnemonic.startswith("ret"):
            nxt = entry + sum(len(y.bytes) for y in acc)
            pad = rb(nxt, 4)
            if pad[0] == 0xCC or pad[:3] == b"\x55\x8b\xec" or pad[0] in (0xC3, 0xC2):
                return acc, nxt, prev
    raise AssertionError(f"extent 未收敛 @ {entry:#x}")


BODIES = {
    0x6F562000: dict(end=0x6F562133, size=307, insns=118, ret="ret 4",
                     sha="8cc1d77c4add58b383e4ad56ddc1ab05811f4590d71107637fe71a1c46025a65",
                     name="AHtc vt+0x430"),
    0x6F561D10: dict(end=0x6F561E12, size=258, insns=101, ret="ret 4",
                     sha="6ddbeb414b9cbdb0611e4689c9f490f4f33979700401fec9e49452721345baa7",
                     name="AOws vt+0x430"),
    0x6F561B30: dict(end=0x6F561C15, size=229, insns=93, ret="ret 4",
                     sha="77e96fe2baba322044702cf5f0c0e3e73143807622b02d93a2bc62f8d9af28b9",
                     name="AUfn vt+0x430"),
    0x6F56D490: dict(end=0x6F56D496, size=6, insns=2, ret="ret",
                     sha="25ff45d2bdbdad46ccf283e963949d7cec8227add86b092e7b66b7a2b480a8f6",
                     name="vt42c_ANfb"),
    0x6F56D4A0: dict(end=0x6F56D4A6, size=6, insns=2, ret="ret",
                     sha="d0f2091217f5955af9c639b7911ef3580225445cca8a16c35058b55d003c8b43",
                     name="vt42c_AUfn"),
    0x6F56D4B0: dict(end=0x6F56D4B6, size=6, insns=2, ret="ret",
                     sha="5b5cbb49213cf9550748053f6a76871e915421f273441673e5d2e7133854b4b6",
                     name="vt42c_AHtb"),
    0x6F56D4C0: dict(end=0x6F56D4C6, size=6, insns=2, ret="ret",
                     sha="5b5cbb49213cf9550748053f6a76871e915421f273441673e5d2e7133854b4b6",
                     name="vt42c_AHtcAOws"),
    0x6F5DC650: dict(end=0x6F5DC656, size=6, insns=2, ret="ret",
                     sha="2db31f4e09597946e56e859813bfdad7046d457c32332c3a882654d1e3ffdf67",
                     name="vt42c_AUdc"),
    0x6F5DC660: dict(end=0x6F5DC666, size=6, insns=2, ret="ret",
                     sha="2db31f4e09597946e56e859813bfdad7046d457c32332c3a882654d1e3ffdf67",
                     name="vt42c_AHhb"),
    0x6F4BF1D0: dict(end=0x6F4BF1D3, size=3, insns=2, ret="ret",
                     sha="4bc724f3b1d0caf4fe369c18cba3102e6c4ea057f63fe1587e3973134a7f755e",
                     name="vt42c_AOcl"),
    0x6F4050E0: dict(end=0x6F405104, size=36, insns=10, ret="ret",
                     sha="8b8a1740b2d0a5bf1a05e4cc6c81eb3f10d58ecdff0751dc68aa1983c48fb074",
                     name="vt42c_Ablo"),
}

EXTENTS = {}
for e in sorted(BODIES):
    meta = BODIES[e]
    insns, end, prev = body_extent(e)
    EXTENTS[e] = (insns, end, prev)
    blob = data[va2off(e):va2off(e) + (end - e)]
    sha = hashlib.sha256(blob).hexdigest()
    check(f"Q0.extent.{e:x}", (end, end - e, len(insns)) == (meta["end"], meta["size"], meta["insns"]),
          f"[{e:#x},{end:#x}) {end - e}B/{len(insns)}条")
    check(f"Q0.sha.{e:x}", sha == meta["sha"], sha[:16] + "…")
    check(f"Q0.prev.{e:x}", prev == 0xCC, f"{prev:#x}")
    rets = [x for x in insns if x.mnemonic.startswith("ret")]
    got_ret = "ret " + rets[-1].op_str if rets[-1].op_str else "ret"
    check(f"Q0.retform.{e:x}", got_ret == meta["ret"], got_ret)
    emit(f"  {meta['name']} {e:#x}: [{e:#x},{end:#x}) {end - e}B/{len(insns)}条 {got_ret} sha={sha[:16]}…")

SITE_TABLE = {
    0x6F562000: [
        (0x6F562013, "call", "0x6f5e38f0", 5),
        (0x6F56205D, "ucomiss", "[0x6fbb81d4]", 7),
        (0x6F562074, "call", "0x6f3cdc00", 5),
        (0x6F562082, "call", "0x6f3f74d0", 5),
        (0x6F56208F, "xor", "eax, 0x80000000", 5),
        (0x6F56209B, "call", "0x6f3f7530", 5),
        (0x6F5620A9, "xor", "eax, 0x80000000", 5),
        (0x6F5620B3, "call", "0x6f57b8f0", 5),
        (0x6F5620BB, "call", "0x6f46f440", 5),
        (0x6F5620D8, "call", "[edx + 0x358]", 6),
        (0x6F5620E7, "call", "0x6f54fb00", 5),
        (0x6F56211C, "call", "[edx + 0x354]", 6),
        (0x6F562125, "call", "0x6f46e090", 5),
    ],
    0x6F561D10: [
        (0x6F561D91, "call", "0x6f511f10", 5),
        (0x6F561D99, "call", "0x6f46f440", 5),
        (0x6F561DBF, "call", "[edx + 0x360]", 6),
        (0x6F561DCE, "call", "0x6f483a10", 5),
        (0x6F561DFB, "call", "[edx + 0x358]", 6),
        (0x6F561E04, "call", "0x6f46e090", 5),
    ],
    0x6F561B30: [
        (0x6F561BAE, "call", "0x6f4b8db0", 5),
        (0x6F561BB6, "call", "0x6f46f440", 5),
        (0x6F561BCE, "call", "[edx + 0x360]", 6),
        (0x6F561BDD, "call", "0x6f483890", 5),
        (0x6F561BFE, "call", "[edx + 0x35c]", 6),
        (0x6F561C07, "call", "0x6f46e090", 5),
    ],
    0x6F4050E0: [
        (0x6F4050E0, "test", "[ecx + 0x20], 0x100000", 7),
        (0x6F4050EE, "push", "0xd01c2", 5),
        (0x6F4050F3, "push", "0x6fb593a0", 5),
        (0x6F4050F8, "add", "ecx, 0x124", 6),
        (0x6F4050FE, "call", "0x6f043700", 5),
    ],
}

for e, sites in SITE_TABLE.items():
    insns = EXTENTS[e][0]
    smap = {x.address: x for x in insns}
    for addr, mne, opsub, nb in sites:
        x = smap.get(addr)
        ok = x is not None and x.mnemonic == mne and opsub in x.op_str and len(x.bytes) == nb
        check(f"S.{e:x}.{addr:x}", ok,
              f"{x.mnemonic} {x.op_str} [{x.bytes.hex()}]" if x else "站不在体界内")

# ---- Q4 微体 imm 值族 ----
MICRO = [
    ("ANfb", 0x6F56D490, 0x100),
    ("AUfn", 0x6F56D4A0, 0x200),
    ("AHtb", 0x6F56D4B0, 0x8000),
    ("AHtcAOws", 0x6F56D4C0, 0x8000),
    ("AUdc", 0x6F5DC650, 1),
    ("AHhb", 0x6F5DC660, 1),
]
for name, e, want in MICRO:
    raw = rb(e, 6)
    imm = struct.unpack_from("<I", raw, 1)[0]
    check(f"Q4.micro.{name}", raw[:1] == b"\xb8" and imm == want and raw[5] == 0xC3,
          f"mov eax,{imm:#x}; ret")
raw = rb(0x6F4BF1D0, 3)
check("Q4.micro.AOcl", raw == bytes.fromhex("33c0c3"), "xor eax,eax; ret")
check("Q4.twins.bytes", rb(0x6F56D4B0, 6) == rb(0x6F56D4C0, 6) and rb(0x6F5DC650, 6) == rb(0x6F5DC660, 6),
      "AHtb≡AHtc/AOws 微体·AUdc≡AHhb 微体（字节级同构）")

# ---- Q5 槽值表＋越界观察 ----
VTS = {
    "AHtb": 0x6FA02BD0, "ANfb": 0x6FA03458, "AUdc": 0x6FA3438C, "AHtc": 0x6FA040C8,
    "AOws": 0x6FA04514, "AUfn": 0x6FA0390C, "AOcl": 0x6F9C8D74, "Ablo": 0x6F9BD6B4,
    "Aply": 0x6FA2561C, "AHwe": 0x6F9D8900, "AOsf": 0x6F9E5E88, "AEbl": 0x6F9C38D0,
    "AOsh": 0x6F9DC610, "AUcs": 0x6F9C5698, "AHhb": 0x6FA33E6C, "AHbz": 0x6F9D0E88,
}
WANT_42C = {
    "AHtb": 0x6F56D4B0, "ANfb": 0x6F56D490, "AUdc": 0x6F5DC650, "AHtc": 0x6F56D4C0,
    "AOws": 0x6F56D4C0, "AUfn": 0x6F56D4A0, "AOcl": 0x6F4BF1D0, "Ablo": 0x6F4050E0,
    "Aply": 0x6F5C5770, "AHwe": 0x6F038BB0, "AOsf": 0x6F038BA0, "AOsh": 0x6F4FC810,
    "AUcs": 0x6F4FC6F0, "AHhb": 0x6F5DC660, "AHbz": 0x6F3DCCC0,
}
WANT_430 = {"AHtc": 0x6F562000, "AOws": 0x6F561D10, "AUfn": 0x6F561B30,
            "AOcl": 0x6F4D2B70, "Ablo": 0x6F4050C0, "Aply": 0x6F5C5750,
            "AHwe": 0x6F038BA0, "AOsh": 0x6F4EBAF0, "AUcs": 0x6F4A9210}
for cls, vt in VTS.items():
    if cls in WANT_42C:
        check(f"Q5.vt42c.{cls}", rd(vt + 0x42C) == WANT_42C[cls], f"{rd(vt + 0x42C):#x}")
for cls, want in WANT_430.items():
    check(f"Q5.vt430.{cls}", rd(VTS[cls] + 0x430) == want, f"{rd(VTS[cls] + 0x430):#x}")
check("Q5.short.ANfb430", rd(0x6FA03458 + 0x430) == 0x73694D43, f"{rd(0x6FA03458 + 0x430):#x}='CMis'")
check("Q5.short.AUdc430", rd(0x6FA3438C + 0x430) == 0x69624143, f"{rd(0x6FA3438C + 0x430):#x}='CAbi'")
check("Q5.short.AEbl42c", rd(0x6F9C38D0 + 0x42C) == 0x69624143, f"{rd(0x6F9C38D0 + 0x42C):#x}='CAbi'")

# ---- Q6 caller 普查 ----
text = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        text = (sva, raw, rsize)
        break
sva, raw, rsize = text
seg = data[raw:raw + rsize]
tset = set(BODIES)
found = {e: 0 for e in sorted(tset)}
for i in range(len(seg) - 5):
    b = seg[i]
    if b == 0xE8 or b == 0xE9:
        rel = struct.unpack_from("<i", seg, i + 1)[0]
        tgt = sva + i + 5 + rel
        if tgt in tset:
            found[tgt] += 1
emit("  Q6 caller 普查（E8/E9 全 .text）：" + ", ".join(f"{e:#x}:{n}" for e, n in sorted(found.items())))
for e, n in sorted(found.items()):
    check(f"Q6.zero.{e:x}", n == 0, f"{n} 站")

# ---- 统计与收尾 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = sum(1 for _, ok in CHECKS if not ok)
emit("")
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-TAIL443-EV（battle 台账 R443）＝vt+0x430 三挂 Buff 体三体＋vt+0x42c 逐类取值器"
     "本体群＋槽值表 16 类＋四体四形槽位矩阵＋新勘正候选⑤。零 REA job、零 crates/ 改动、"
     "零 War3.exe 启动/attach。")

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
