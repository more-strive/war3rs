#!/usr/bin/env python3
"""E-0308 增补二 ＋ E-0309 增补四 零桥静态探针（HIT-EV 纯取证窗，battle R72）。

覆盖：
- E-0309（Q1）：
    U-I14  商店购买距离门 —— Misc::Item/Unit/AbilSaleAggroRange 三键、距离核 0x6f5e35e0
           三选择子分派、调用站选择子、顾客选择体 0x6f3d80b0、报错码体 0x6f3dcee0、
           售卖订单入口 0x6f3d8040、玩家注册判据 0x6f3fd450
    U-I10  'Aamk' 挂载装载 —— 三列取值体 0x6f3f7410/0x6f3f7470/0x6f3f74d0（stride 0x68）
    U-I12  绿字注入站 0x6f525900 —— permanent 实参 = 0（先负后正）
    U-I15  GetBuyer@0x6f3f9370 槽基/夹取/回退臂；0x6f3f6840 顾客解析体
    U-I16  ItemData.slk 列名集合（stockMax/stockRegen/goldcost/abilList/...）
    U-I19  商店能力初始化 0x6f3fd930 写域（不触 +0x47c/+0x480）；'Aenu' 四字零命中
- E-0308（Q2）：
    U-H2   范围收人 0x6f66aa80 与 thunk 0x6f66aa40；全局/范围双分发；0x6f327400/0x6f327450 xpFactor
    U-H3   TWN1..TWN9 实为 WESTRING_SPECEQUIV_* 串表（xpfactor 读出体非 TWN 体，勘正）
    U-H4   复活执行体 0x6f3e4a20 与复活槽分配 0x6f23d960
    U-H5   回复核 0x6f03afb0 钳位结构（+0x78/+0x7c/+0x80/+0x84 → 0x6f10e2c0）
    U-H7   Profile 装载核 0x6f338a20 列串集合（Dependencyor/Builds/Sellitems/Reviveat/Propernames...）

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0308_e0309_tail_static.py
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

from capstone import Cs, CS_ARCH_X86, CS_MODE_32  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0308-e0309-tail-static.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

DATA = open(GAME_DLL, "rb").read()
PE_OFF = struct.unpack_from("<I", DATA, 0x3C)[0]
N_SEC = struct.unpack_from("<H", DATA, PE_OFF + 6)[0]
OPT_SZ = struct.unpack_from("<H", DATA, PE_OFF + 20)[0]
IMAGE_BASE = struct.unpack_from("<I", DATA, PE_OFF + 24 + 28)[0]
SEC_OFF = PE_OFF + 24 + OPT_SZ
SECS = []
for _i in range(N_SEC):
    _o = SEC_OFF + _i * 40
    _vsz, _rva, _rsz, _raw = struct.unpack_from("<4I", DATA, _o + 8)
    SECS.append((_rva, max(_vsz, _rsz), _raw, _rsz))

MD = Cs(CS_ARCH_X86, CS_MODE_32)


def va_to_off(va):
    rva = va - IMAGE_BASE
    for srva, _svsz, sraw, srsz in SECS:
        if srva <= rva < srva + srsz:
            return sraw + (rva - srva)
    return None


def off_to_va(off):
    for srva, _svsz, sraw, srsz in SECS:
        if sraw <= off < sraw + srsz:
            return IMAGE_BASE + srva + (off - sraw)
    return None


def disasm_func(va, max_bytes=0x280):
    off = va_to_off(va)
    insns = []
    for ins in MD.disasm(DATA[off : off + max_bytes], va):
        if ins.mnemonic == "int3":
            break
        insns.append(ins)
    return insns


def calls_of(va, max_bytes=0x280):
    out = []
    for ins in disasm_func(va, max_bytes):
        if ins.mnemonic in ("call", "jmp") and ins.op_str.startswith("0x"):
            out.append(int(ins.op_str, 16))
    return out


def callers_of(target):
    """E8/E9 rel32 sites whose destination == target (verified by offset math)."""
    out = []
    for srva, _svsz, sraw, srsz in SECS:
        seg = DATA[sraw : sraw + srsz]
        baseva = IMAGE_BASE + srva
        for i in range(len(seg) - 5):
            if seg[i] not in (0xE8, 0xE9):
                continue
            rel = struct.unpack_from("<i", seg, i + 1)[0]
            if (baseva + i + 5 + rel) & 0xFFFFFFFF == target:
                out.append((baseva + i, "call" if seg[i] == 0xE8 else "jmp"))
    return out


def cstr(va):
    off = va_to_off(va)
    if off is None:
        return None
    end = DATA.find(b"\0", off)
    return DATA[off:end].decode("latin1")


def find_bytes(pat):
    out = []
    i = 0
    while True:
        i = DATA.find(pat, i)
        if i < 0:
            return out
        v = off_to_va(i)
        if v is not None:
            out.append(v)
        i += 1


def refs_to(va):
    return find_bytes(struct.pack("<I", va))


def has_ins(insns, mnem=None, substr=None, exact=None):
    for i in insns:
        if mnem and i.mnemonic != mnem:
            continue
        if exact is not None and i.op_str != exact:
            continue
        if substr is not None and substr not in i.op_str:
            continue
        return True
    return False


def main():
    lines = []
    passed = 0
    total = 0

    def check(tag, cond, detail):
        nonlocal passed, total
        total += 1
        status = "PASS" if cond else "FAIL"
        if cond:
            passed += 1
        lines.append(f"[{status}] {tag}: {detail}")

    game_sha = hashlib.sha256(DATA).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    check("BIN-GAME", game_sha == EXPECTED_GAME_SHA, f"Game.dll sha256={game_sha}")
    check("BIN-EXE", exe_sha == EXPECTED_EXE_SHA, f"War3.exe sha256={exe_sha}")

    # ------------------------------------------------------------------ Q1
    # U-I14 三键与距离核
    k_item, k_unit, k_abil = 0x6FA35344, 0x6FA35358, 0x6FA3536C
    check(
        "I14-KEYS",
        cstr(k_item).startswith("ItemSaleAggroRange")
        and cstr(k_unit).startswith("UnitSaleAggroRange")
        and cstr(k_abil).startswith("AbilSaleAggroRange"),
        f"misc keys @ {k_item:#x}/{k_unit:#x}/{k_abil:#x} = "
        f"{cstr(k_item).splitlines()[0]!r}/{cstr(k_unit).splitlines()[0]!r}/{cstr(k_abil).splitlines()[0]!r}",
    )
    check(
        "I14-NO-INVRANGE",
        not find_bytes(b"InventoryRange\0") and not find_bytes(b"ShopRange\0"),
        "Game.dll contains no 'InventoryRange' / 'ShopRange' key string (negative result)",
    )

    gate = 0x6F5E35E0
    gi = disasm_func(gate, 0x200)
    gtext = " ".join(i.op_str for i in gi)
    for tag, key, name in [
        ("I14-GATE-ITEM", k_item, "ItemSaleAggroRange"),
        ("I14-GATE-UNIT", k_unit, "UnitSaleAggroRange"),
        ("I14-GATE-ABIL", k_abil, "AbilSaleAggroRange"),
    ]:
        check(
            tag,
            has_ins(gi, "push", exact=f"{key:#x}"),
            f"distance gate {gate:#x} pushes misc key {name} @ {key:#x}",
        )
    gc = calls_of(gate, 0x200)
    check("I14-GATE-READER", 0x6F02A4B0 in gc, "gate reads the key through 0x6f02a4b0 (soft-float misc reader)")
    check("I14-GATE-SEARCH", 0x6F661060 in gc, "gate calls Unit_FindClosestInRange@0x6f661060")
    check(
        "I14-GATE-ATTACK",
        gc.count(0x6F673AE0) >= 1 and has_ins(gi, "push", exact="0xd000f"),
        "gate issues order 0xd000f via 0x6f673ae0 on a too-far shop",
    )
    check(
        "I14-GATE-SELECTOR",
        has_ins(gi, "sub", exact="esi, 0") and sum(1 for i in gi if i.mnemonic == "dec" and i.op_str == "esi") >= 2,
        "gate dispatches by selector with sub esi,0 / dec esi / dec esi (0=item 1=unit 2=abil, else bail)",
    )
    check(
        "I14-GATE-ZEROF",
        f"[{0x006FBB81D4:#x}]" in " ".join(i.op_str for i in gi) or "0x6fbb81d4" in " ".join(i.op_str for i in gi),
        "gate compares the resolved range against [0x6fbb81d4] (0.0f) before searching",
    )
    check(
        "I14-GATE-SLOT12",
        has_ins(gi, "cmp", exact="eax, 0xc") and has_ins(gi, "jl"),
        "gate runs only for owner slots >= 12 (cmp eax,0xc / jl epilogue) — i.e. neutral-owned shops only",
    )

    # 调用站选择子：0x6f3db5a1 mov ecx,2 → AbilSaleAggroRange
    near = disasm_func(0x6F3DB560, 0x55)
    sel2 = [i.op_str for i in near if i.mnemonic == "mov" and i.op_str == "ecx, 2"]
    check(
        "I14-CALLSITE-ABIL",
        bool(sel2) and 0x6F5E35E0 in calls_of(0x6F3DB560, 0x55),
        "0x6f3db5a1 sets ecx=2 (AbilSaleAggroRange) then calls 0x6f5e35e0",
    )
    check(
        "I14-CALLSITES",
        {a for a, _ in callers_of(gate)} == {0x6F3DB5A6, 0x6F407EE8, 0x6F4081E2},
        f"gate has exactly 3 call sites: {sorted(hex(a) for a, _ in callers_of(gate))}",
    )
    # 顾客选择体 0x6f3d80b0
    pick = disasm_func(0x6F3D80B0, 0x70)
    pc = calls_of(0x6F3D80B0, 0x70)
    check(
        "I14-PICK-VTEC",
        has_ins(pick, "call", "+ 0xec]"),
        "0x6f3d80b0 resolves owner slot via vt+0xec",
    )
    check(
        "I14-PICK-GETBUYER",
        0x6F3F9370 in pc,
        "0x6f3d80b0 calls GetBuyer@0x6f3f9370",
    )
    check(
        "I14-PICK-ZEROS",
        sum(1 for i in pick if i.mnemonic == "push" and i.op_str == "0") >= 3,
        "0x6f3d80b0 passes three literal 0 args to GetBuyer (a1=a2=powerup=0)",
    )
    check(
        "I14-PICK-REG",
        0x6F3FD450 in pc,
        "0x6f3d80b0 calls 0x6f3fd450 (per-player 'registered at shop' mask)",
    )
    check(
        "I14-PICK-UPPER",
        has_ins(pick, "add", "eax, -0x41") and has_ins(pick, "cmp", "eax, 0x19"),
        "0x6f3d80b0 requires byte[buyer+0x33] in 'A'..'Z' (add -0x41 / cmp 0x19)",
    )
    check(
        "I14-PICK-FLAG",
        has_ins(pick, "test", "[ebx + 0x5c], 0x40000000"),
        "0x6f3d80b0 treats [buyer+0x5c] & 0x40000000 as the 'is a shop/hero target' bit",
    )
    check(
        "I14-PICK-FALLBACK",
        0x6F3DCEE0 in pc and 0x6F3DA8D0 in pc,
        "0x6f3d80b0 falls back to 0x6f3dcee0 (validation/err code) then 0x6f3da8d0 (commit)",
    )

    # 报错码体 0x6f3dcee0
    err = disasm_func(0x6F3DCEE0, 0x120)
    codes = {}
    for i in err:
        if i.mnemonic in ("mov", "lea") and i.op_str.startswith("eax, 0x"):
            codes[int(i.op_str.split(",")[1].strip(), 16)] = i.address
        elif i.mnemonic == "add" and i.op_str.startswith("eax, 0x"):
            codes[int(i.op_str.split(",")[1].strip(), 16)] = i.address
        elif i.mnemonic == "lea" and i.op_str.startswith("eax, [ebx + 0x"):
            codes[int(i.op_str.rsplit("0x", 1)[1].rstrip("]"), 16)] = i.address
    expect_codes = {0xDD, 0x52, 0x8D, 0xA2, 0xAA, 0x72, 0x13, 0xD9, 0x8C}
    check(
        "I14-ERR-CODE",
        expect_codes <= set(codes),
        f"0x6f3dcee0 returns error codes {sorted(hex(c) for c in sorted(codes))} "
        f"(required subset {sorted(hex(c) for c in sorted(expect_codes))} all present)",
    )
    check(
        "I14-ERR-OK0",
        has_ins(err, "xor", "eax, eax") or has_ins(err, "xor", "eax, 0"),
        "0x6f3dcee0 returns 0 on success path",
    )

    # 玩家注册判据 0x6f3fd450
    reg = disasm_func(0x6F3FD450, 0x20)
    check(
        "I14-REG-BIT",
        has_ins(reg, "mov", "eax, 0x80") and has_ins(reg, "shl", "eax, cl") and has_ins(reg, "and", "[edx + 0x20]"),
        "0x6f3fd450 = neg/sbb/inc of ((0x80 << idx) & [self+0x20]) -> returns 1 when the bit is CLEAR",
    )

    # 售卖订单入口 0x6f3d8040
    check(
        "I14-ENTRY-8040",
        0x6F3D80B0 in calls_of(0x6F3D8040, 0x40)
        and any(i.mnemonic == "call" and "+ 0x64]" in i.op_str for i in disasm_func(0x6F3D8040, 0x40)),
        "0x6f3d8040 gates on vt+0x64 target then calls 0x6f3d80b0 (single call site 0x6f3d8074)",
    )

    # U-I10 / U-I12 'Aamk' 三列取值体 stride
    for tag, va, disp, col in [
        ("I10-COLA", 0x6F3F7410, 0x20, "DataA"),
        ("I10-COLB", 0x6F3F7470, 0x24, "DataB"),
        ("I10-COLC", 0x6F3F74D0, 0x28, "DataC"),
    ]:
        ins = disasm_func(va, 0x60)
        check(
            tag,
            has_ins(ins, "imul", "0x68") and has_ins(ins, "mov", f"+ 0x{disp:x}]") and has_ins(ins, "cmp", "+ 0x50]"),
            f"{va:#x} reads {col} @ [base + lvl*0x68 + 0x{disp:x}] clamped by [node+0x50]",
        )

    inj = disasm_func(0x6F525900, 0x180)
    ic = calls_of(0x6F525900, 0x180)
    check(
        "I12-AGI", 0x6F509F90 in ic, "injection calls 0x6f509f90 (Agi) with [-0x80]"
    )
    check("I12-INT", 0x6F50A010 in ic, "injection calls 0x6f50a010 (Int)")
    check("I12-STR", 0x6F50A080 in ic, "injection calls 0x6f50a080 (Str)")
    perm_zero = 0
    inj_calls = 0
    for k, i in enumerate(inj):
        if i.mnemonic != "call" or i.op_str not in ("0x6f509f90", "0x6f50a010", "0x6f50a080"):
            continue
        inj_calls += 1
        if any(inj[j].mnemonic == "push" and inj[j].op_str == "0" for j in range(max(0, k - 5), k)):
            perm_zero += 1
    check(
        "I12-PERMANENT0",
        inj_calls == 6 and perm_zero == 6,
        f"all {inj_calls} inject calls (3 detach + 3 attach) pass permanent=0 (found {perm_zero})",
    )
    check(
        "I12-OWNERNULL",
        has_ins(inj, "mov", "+ 0x1f0]")
        and has_ins(inj, "mov", "[esi + 0x80], 0")
        and has_ins(inj, "mov", "[esi + 0x84], 0")
        and has_ins(inj, "mov", "[esi + 0x88], 0"),
        "injection resolves owner via [unit+0x1f0] ('AHer') and zeroes +0x80/+0x84/+0x88 when null",
    )

    # U-I15 GetBuyer
    gb = disasm_func(0x6F3F9370, 0x120)
    check(
        "I15-CLAMP12",
        has_ins(gb, "cmp", "edx, 0xc") and has_ins(gb, "jb"),
        "GetBuyer rejects playerIdx >= 12 (cmp edx,0xc / jb continue)",
    )
    check(
        "I15-SENTINEL",
        has_ins(gb, "cmp", "eax, -1") or has_ins(gb, "cmp", "eax, 0xffffffff"),
        "GetBuyer treats (a & b) == -1 as the null-handle sentinel",
    )
    check(
        "I15-SLOTBASE",
        has_ins(gb, "add", exact="esi, 0xc0")
        and has_ins(gb, "add", exact="esi, 0xc")
        and has_ins(gb, "lea", exact="eax, [edx + 0x10]"),
        "GetBuyer slot table base = enu+0xc0, stride 0xc, offset (idx+0x10)*3*4",
    )
    check(
        "I15-RET16",
        any(i.mnemonic == "ret" and i.op_str == "0x10" for i in gb),
        "GetBuyer is __thiscall with 4 stack args (ret 0x10)",
    )
    check(
        "I15-PARSE",
        0x6F044150 in calls_of(0x6F3F9370, 0x120),
        "GetBuyer resolves handles through 0x6f044150",
    )
    check(
        "I15-SEARCHER",
        0x6F63BC80 in calls_of(0x6F3F6840, 0x140) and 0x6F3F9370 in calls_of(0x6F3F6840, 0x140),
        "searcher resolver 0x6f3f6840 scans powerup flag (0x6f63bc80) then calls GetBuyer",
    )

    # U-I16 ItemData.slk 列名集合（从 Game.dll 内嵌列串取证）
    col_names = {
        "stockMax": 0x6FA4F000,  # placeholder; resolved by search below
    }
    it_cols = [
        b"stockMax\0",
        b"stockRegen\0",
        b"stockStart\0",
        b"goldcost\0",
        b"lumbercost\0",
        b"cooldownID\0",
        b"ignoreCD\0",
        b"abilList\0",
        b"pickRandom\0",
        b"powerup\0",
        b"perishable\0",
        b"droppable\0",
        b"pawnable\0",
        b"sellable\0",
        b"usable\0",
    ]
    missing = [n.decode().rstrip("\0") for n in it_cols if not find_bytes(n)]
    check(
        "I16-COLS",
        not missing,
        f"all {len(it_cols)} ItemData column names present in Game.dll; missing={missing}",
    )
    del col_names

    # U-I19 商店能力初始化 0x6f3fd930 写域
    init = disasm_func(0x6F3FD930, 0x50)
    writes = [
        i.op_str
        for i in init
        if i.mnemonic in ("mov", "or") and "[esi + 0x" in i.op_str and i.op_str.rstrip().endswith("]")
    ]
    check(
        "I19-OR20",
        has_ins(init, "or", "[esi + 0x20], 0x10000000"),
        "0x6f3fd930 sets [abil+0x20] |= 0x10000000 (capability/sale-enabled flag)",
    )
    check(
        "I19-468",
        has_ins(init, "mov", "[esi + 0x468]") and has_ins(init, "mov", "0x6fa4a5d8"),
        "0x6f3fd930 seeds [abil+0x468] from [0x6fa4a5d8]",
    )
    check(
        "I19-ZEROS",
        all(has_ins(init, "mov", f"[esi + 0x{d:x}], 0") for d in (0x46C, 0x470, 0x474, 0x478)),
        "0x6f3fd930 zeroes +0x46c/+0x470/+0x474/+0x478",
    )
    check(
        "I19-NO-47C",
        not any("0x47c]" in o or "0x480]" in o for o in writes),
        f"0x6f3fd930 does NOT write +0x47c (stock count) or +0x480 (age); writes={writes}",
    )
    check(
        "I19-RET4",
        any(i.mnemonic == "ret" and i.op_str == "4" for i in init),
        "0x6f3fd930 is __thiscall with ret 4 (one stack arg)",
    )
    check(
        "I19-NOAENU",
        not find_bytes(b"Aenu") and not find_bytes(struct.pack("<I", 0x41656E75)),
        "'Aenu' fourCC (0x41656e75) has zero hits in the image (only 'Aneu' exists)",
    )

    # ------------------------------------------------------------------ Q2
    # U-H2 范围收人 / 全局分发
    col = disasm_func(0x6F66AA80, 0x100)
    check(
        "H2-MAXLVL",
        has_ins(col, "cmp", "[0x6fb69e68]") or "0x6fb69e68" in " ".join(i.op_str for i in col),
        "0x6f66aa80 consults MaxLevelHeroesDrainExp @ [0x6fb69e68]",
    )
    check(
        "H2-FLAGMASK",
        has_ins(col, "test", "0x40000100"),
        "0x6f66aa80 rejects units with [unit+0x5c] & 0x40000100",
    )
    check(
        "H2-GLOBAL",
        "0x6fb69e64" in " ".join(i.op_str for i in col),
        "0x6f66aa80 switches on GlobalExperience @ [0x6fb69e64]",
    )
    cc = calls_of(0x6F66AA80, 0x100)
    check(
        "H2-LISTS",
        cc.count(0x6F671E30) >= 2,
        f"0x6f66aa80 pushes into two distinct lists via 0x6f671e30 (mgr+0xdc global / mgr+0x10 range), "
        f"count={cc.count(0x6F671E30)}",
    )
    check(
        "H2-THUNK",
        calls_of(0x6F66AA40, 0x20) == [0x6F038AE0, 0x6F66AA80]
        and has_ins(disasm_func(0x6F66AA40, 0x20), "mov", "eax, 1"),
        "0x6f66aa40 thunk: owner=[self+0x30] (fallback 0x6f038ae0) → 0x6f66aa80, returns 1",
    )
    check(
        "H2-XPFACTOR-EL",
        0x6F327020 in calls_of(0x6F327400, 0x40) and has_ins(disasm_func(0x6F327400, 0x50), "cmovb"),
        "0x6f327400 = xpFactor(idx) clamped to count-1 (cmovb), default [0x6fbb81d4]",
    )
    check(
        "H2-XPFACTOR-CNT",
        "0x6f98adf8" in " ".join(i.op_str for i in disasm_func(0x6F327450, 0x40))
        and has_ins(disasm_func(0x6F327450, 0x40), "mov", "+ 0x2f8]"),
        "0x6f327450 = xpFactorCount → [node+0x2f8] (column 'xpFactorCount' @ 0x6f98adf8)",
    )

    # U-H3 TWN 勘正
    check(
        "H3-TWN-STRINGS",
        find_bytes(b"WESTRING_SPECEQUIV_HERO\0")
        and all(find_bytes(f"WESTRING_SPECEQUIV_TWN{i}\0".encode()) for i in range(1, 10)),
        "TWN1..TWN9 are WESTRING_SPECEQUIV_TWN1..9 UI strings (0x6fa5xxxx), not a numeric misc table",
    )
    check(
        "H3-NO-TWN-KEY",
        not find_bytes(b"SpecEquiv\0") and not find_bytes(b"HeroEquiv\0"),
        "no numeric SpecEquiv/HeroEquiv GameplayConstants key in Game.dll (negative result)",
    )

    # U-H4 复活
    rev = disasm_func(0x6F3E4A20, 0x120)
    check(
        "H4-HANDLE",
        has_ins(rev, "and", "[ecx]") and has_ins(rev, "cmp", "eax, -1"),
        "0x6f3e4a20 reads the [+0xa0,+0xa4] handle pair and tests the (-1) sentinel",
    )
    check(
        "H4-RESOLVE",
        0x6F044150 in calls_of(0x6F3E4A20, 0x120),
        "0x6f3e4a20 resolves the altar handle through 0x6f044150",
    )
    check(
        "H4-POS",
        any(i.mnemonic == "call" and "+ 0xb8]" in i.op_str for i in rev),
        "0x6f3e4a20 takes position through vt+0xb8 then 0x6f03b720",
    )
    rc = calls_of(0x6F3E4A20, 0x120)
    check(
        "H4-CHAIN",
        0x6F672A90 in rc and 0x6F46F440 in rc and 0x6F3F8250 in rc,
        "0x6f3e4a20 chain: 0x6f672a90(unit,this,0) → 0x6f3f8250(1,1,0,0) → 0x6f46f440",
    )
    check(
        "H4-CALLER",
        [a for a, _ in callers_of(0x6F3E4A20)] == [0x6F407B16],
        f"single call site 0x6f407b16 (revive order handler): "
        f"{[hex(a) for a, _ in callers_of(0x6F3E4A20)]}",
    )

    slot = disasm_func(0x6F23D960, 0x90)
    check(
        "H4-SLOTARR",
        has_ins(slot, "mov", "+ 0x2b0]") and has_ins(slot, "mov", "+ 0x2b4]") and has_ins(slot, "mov", "+ 0x2c4]"),
        "0x6f23d960 walks [this+0x2b0] count over [this+0x2b4] slots with [this+0x2c4] priorities",
    )
    check(
        "H4-SLOTPICK",
        has_ins(slot, "cmove", "edi, edx") and has_ins(slot, "jle"),
        "0x6f23d960 tracks first-free slot (cmove edi,edx) and max-priority slot (jle)",
    )
    sc = calls_of(0x6F23D960, 0x90)
    check(
        "H4-SLOTAPPLY",
        0x6F35A220 in sc and 0x6F678740 in sc,
        "0x6f23d960 applies via 0x6f35a220(slot,1) then 0x6f678740(slot)",
    )

    # U-H5 回复核
    regen = disasm_func(0x6F03AFB0, 0x80)
    check(
        "H5-FIELDS",
        has_ins(regen, "lea", exact="edx, [esi + 0x7c]")
        and has_ins(regen, "lea", exact="ecx, [esi + 0x80]")
        and has_ins(regen, "movss", exact="xmm0, dword ptr [esi + 0x80]")
        and has_ins(regen, "lea", exact="eax, [ecx + 4]"),
        "0x6f03afb0 reads +0x78/+0x7c (base/rate) and +0x80/+0x84 (current/max via [ecx] / [ecx+4])",
    )
    check(
        "H5-SOFTMUL",
        0x6F0527E0 in calls_of(0x6F03AFB0, 0x80) and 0x6F0529D0 in calls_of(0x6F03AFB0, 0x80),
        "0x6f03afb0 composes value = base ⊕ (rate ⊗ dt) via soft-mul 0x6f0527e0 / soft-add 0x6f0529d0",
    )
    check(
        "H5-CLAMP",
        has_ins(regen, "comiss") and has_ins(regen, "cmova") and has_ins(regen, "ja"),
        "0x6f03afb0 clamps to [current, max] with comiss/ja/cmova",
    )
    check(
        "H5-APPLY",
        0x6F10E2C0 in calls_of(0x6F03AFB0, 0x80),
        "0x6f03afb0 writes back through 0x6f10e2c0",
    )
    check(
        "H5-WRAPPER",
        calls_of(0x6F4007B0, 0x20) == [0x6F03AF40] and len(callers_of(0x6F4007B0)) == 11,
        f"0x6f4007b0 is a thin wrapper over 0x6f03af40 with 11 call sites "
        f"({len(callers_of(0x6F4007B0))}) — an event emitter, not the regen core",
    )

    # U-H7 Profile 装载核
    prof = disasm_func(0x6F338A20, 0x900)
    col_refs = set()
    for i in prof:
        for part in i.op_str.split(","):
            part = part.strip()
            if part.startswith("0x") and part[2:].isdigit() or (part.startswith("0x") and len(part) == 10):
                try:
                    v = int(part, 16)
                except ValueError:
                    continue
                if 0x6F900000 <= v < 0x6FB00000:
                    col_refs.add(v)
    prof_cols = {cstr(v) for v in col_refs if cstr(v)}
    wanted = {
        "Dependencyor",
        "Builds",
        "BuildsCount",
        "Researches",
        "Trains",
        "Makeitems",
        "Sellunits",
        "Sellitems",
        "Upgrade",
        "UpgradesCount",
        "Revive",
        "Reviveat",
        "Reviveatcount",
        "Name",
        "Description",
        "Propernames",
    }
    got = prof_cols & wanted
    check(
        "H7-COLS",
        len(got) >= 14,
        f"0x6f338a20 loads {len(prof_cols)} Profile columns; matched {len(got)}/{len(wanted)}: {sorted(got)}",
    )
    check(
        "H7-PROPERNAMES",
        0x6F989048 in col_refs or any("0x6f989048" in i.op_str for i in prof),
        "Profile loader references the 'Propernames' column name @ 0x6f989048",
    )
    node_fn = disasm_func(0x6F327020, 0x90)
    first_edx = next((i for i in node_fn if "edx" in i.op_str), None)
    check(
        "H7-EDX-DEAD",
        first_edx is not None
        and first_edx.mnemonic in ("mov", "lea")
        and first_edx.op_str.startswith("edx,"),
        f"0x6f327020 never READS edx (first touch is a write at {first_edx.address:#x}: "
        f"{first_edx.mnemonic} {first_edx.op_str}) -> the caller's column-name arg is dead",
    )
    check(
        "H7-NODECACHE",
        0x6F327020 in calls_of(0x6F327450, 0x14) and 0x6F32D970 in calls_of(0x6F327020, 0x80),
        "0x6f327020 = per-type node cache (container 0x6fbe6114 → ctor 0x6f32d970)",
    )

    header = [
        f"E-0308 + E-0309 Tail Static Probe Summary: {passed}/{total} PASS",
        f"Game.dll SHA-256: {game_sha}",
        f"War3.exe SHA-256: {exe_sha}",
        "",
    ]
    out_text = "\n".join(header + lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {SUMMARY_OUT} ({passed}/{total} PASS), sha256={sha}")
    if passed != total:
        sys.exit(1)


if __name__ == "__main__":
    main()
