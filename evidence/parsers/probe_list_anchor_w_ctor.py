# -*- coding: utf-8 -*-
"""LIST-ANCHOR-W 阶段一取证探针：CMapList ctor 全形零桥补体（屏 5/6/9/10/13/14 行几何沿承面）。

用法：
  python -I evidence/parsers/probe_list_anchor_w_ctor.py          # 打印并自检
  python -I evidence/parsers/probe_list_anchor_w_ctor.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_anchor_w_ctor.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-anchor-w-20261215.md 阶段一②；E-0320② 只载
「CMapList ctor 0x6f288c24 站＝+0x65c=0x4f＋调 FUN_6f29e5b0」两行为——本窗补真入口
FUN_6f288bc0 全形 36 条并钉「行几何零覆写」负结论）：
  Q1 CMapList ctor（FUN_6f288bc0，ret 4）：
     基 ctor 调用 FUN_6f288a90(this,[ebp+8],0,0)（站 0x6f288bf0；E-0169 L92 ctor
     值站四内缩 0.013125f×4／行高 0.02f／行距 0 由此沿承）→ 主表 0x6f9785fc
     （E-0317③ 同值）/布局表 0x6f97877c（新钉）→ 就绪双旗 +0x23c/+0x240 清零 →
     +0x65c=0x4f（E-0320② 站对合）→ FUN_6f29e5b0(0)。
     负结论双通道：①指令面全形普查＝体内 mov 写站穷举恰六处、零几何域写站；
     ②字节面普查＝体区间 [入口, ret] 内 C7 86/C7 46/89 86/89 46 对
     +0x200/+0x204/+0x208/+0x20c/+0x230/+0x234 六偏移编码零命中。
  Q2 RTTI 对合：主表 0x6f9785fc COL→TD 名＝CMapList（查库 e0325m focusres
     RTTI 表同值 join）。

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
    r32,
    rstr,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "list-anchor-w-e0320.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

CTOR_ENTRY = 0x6F288BC0
CTOR_END = 0x6F288C47  # ret 4（C2 04 00）站 0x6f288c44 之后的下一字节（体区间右开）
GEOM_OFFSETS = (0x200, 0x204, 0x208, 0x20C, 0x230, 0x234)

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


def call_target(va):
    off = va2off(secs, va)
    assert data[off] == 0xE8, f"0x{va:x} 非 E8"
    rel = struct.unpack_from("<i", data, off + 1)[0]
    return (va + 5 + rel) & 0xFFFFFFFF


def disasm_body(entry, end):
    off = va2off(secs, entry)
    code = data[off : off + (end - entry)]
    out = []
    for i in md.disasm(code, entry):
        out.append((i.address, i.size, f"{i.mnemonic} {i.op_str}"))
    return out


def rtti_name(vt):
    col = r32(data, secs, vt - 4)
    td = r32(data, secs, col + 0xC)
    return rstr(data, secs, td + 8, 64)


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")
    emit("## Q1 CMapList ctor 全形（真入口 FUN_6f288bc0；E-0320② 所载 0x6f288c24=站址非入口）")
    emit("函数入口=0x6f288bc0 站点=0x6f288c24")
    body = disasm_body(CTOR_ENTRY, CTOR_END)
    check("q1_entry_prologue", data[va2off(secs, CTOR_ENTRY) : va2off(secs, CTOR_ENTRY) + 3] == b"\x55\x8b\xec")
    check("q1_body_len", len(body) == 36, f"{len(body)} 条")
    # 站级钉值（指令文本恒等）
    sta = {a: t for a, _, t in body}
    check("q1_seh_push", sta.get(0x6F288BC3) == "push -1", sta.get(0x6F288BC3))
    check("q1_seh_handler", sta.get(0x6F288BC5) == "push 0x6f8cf318", sta.get(0x6F288BC5))
    check("q1_basector_arg2", sta.get(0x6F288BE9) == "push 0", sta.get(0x6F288BE9))
    check("q1_basector_arg3", sta.get(0x6F288BEB) == "push 0", sta.get(0x6F288BEB))
    check("q1_basector_arg1", sta.get(0x6F288BED) == "push dword ptr [ebp + 8]", sta.get(0x6F288BED))
    check(
        "q1_basector_call",
        data[va2off(secs, 0x6F288BF0)] == 0xE8 and call_target(0x6F288BF0) == 0x6F288A90,
        f"call 0x{call_target(0x6F288BF0):x}（E-0169 L92 CListBoxWar3 ctor）",
    )
    check("q1_vtable", sta.get(0x6F288C00) == "mov dword ptr [esi], 0x6f9785fc", sta.get(0x6F288C00))
    check("q1_layoutvt", sta.get(0x6F288C06) == "mov dword ptr [esi + 0xb4], 0x6f97877c", sta.get(0x6F288C06))
    check("q1_ready_23c", sta.get(0x6F288C10) == "mov dword ptr [esi + 0x23c], 0", sta.get(0x6F288C10))
    check("q1_ready_240", sta.get(0x6F288C1A) == "mov dword ptr [esi + 0x240], 0", sta.get(0x6F288C1A))
    check("q1_pref_65c", sta.get(0x6F288C24) == "mov dword ptr [esi + 0x65c], 0x4f", sta.get(0x6F288C24))
    check(
        "q1_init_call",
        data[va2off(secs, 0x6F288C2E)] == 0xE8 and call_target(0x6F288C2E) == 0x6F29E5B0,
        f"call 0x{call_target(0x6F288C2E):x}（FUN_6f29e5b0(0)＝E-0320②）",
    )
    check("q1_ret4", sta.get(0x6F288C44) == "ret 4", sta.get(0x6F288C44))
    # 负结论通道①：指令面 [esi..] 对象域写站穷举＝恰五处、零几何域
    # （栈局部 [ebp-..] 与 SEH fs:[0] 不属对象域，不入集）
    writes = [(a, t) for a, _, t in body if t.startswith("mov dword ptr [esi")]
    emit("")
    emit("体内 mov dword ptr [esi..] 对象域写站全表：")
    for a, t in writes:
        emit(f"  0x{a:08x}: {t}")
    write_set = {t for _, t in writes}
    expect_set = {
        "mov dword ptr [esi], 0x6f9785fc",
        "mov dword ptr [esi + 0xb4], 0x6f97877c",
        "mov dword ptr [esi + 0x23c], 0",
        "mov dword ptr [esi + 0x240], 0",
        "mov dword ptr [esi + 0x65c], 0x4f",
    }
    check("q1_neg_ins_census", write_set == expect_set, f"{len(writes)} 处对象域写站")
    geom_hits_ins = [(a, t) for a, t in writes if any(f"+ 0x{o:x}" in t for o in GEOM_OFFSETS)]
    check("q1_neg_ins_geom_zero", not geom_hits_ins, f"几何域写站 {len(geom_hits_ins)} 处")
    # 负结论通道②：字节面编码普查（体区间）
    body_bytes = data[va2off(secs, CTOR_ENTRY) : va2off(secs, CTOR_END)]
    emit("")
    emit("体区间字节面几何域编码普查（C7 86 disp32 imm32 / C7 46 disp8 imm32 / 89 86 disp32 / 89 46 disp8）：")
    byte_hits = []
    for o in GEOM_OFFSETS:
        pats = []
        if o <= 0x7F:
            pats.append(b"\xc7\x46" + bytes([o]))  # mov [esi+disp8], imm32
            pats.append(b"\x89\x4e" + bytes([o]))  # mov [esi+disp8], ecx
            pats.append(b"\x89\x46" + bytes([o]))  # mov [esi+disp8], eax
        else:
            pats.append(b"\xc7\x86" + struct.pack("<I", o))  # mov [esi+disp32], imm32
            pats.append(b"\x89\x8e" + struct.pack("<I", o))  # mov [esi+disp32], ecx
            pats.append(b"\x89\x86" + struct.pack("<I", o))  # mov [esi+disp32], eax
        for p in pats:
            k = body_bytes.find(p)
            while k >= 0:
                byte_hits.append((o, p.hex(), CTOR_ENTRY + k))
                k = body_bytes.find(p, k + 1)
    check("q1_neg_byte_geom_zero", not byte_hits, f"字节面命中 {len(byte_hits)} 处")
    emit("")
    emit("## Q2 RTTI 对合")
    check("q2_rtti_main", rtti_name(0x6F9785FC) == ".?AVCMapList@@", rtti_name(0x6F9785FC))

    fails = [n for n, ok in CHECKS if not ok]
    emit("")
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len(fails)}")
    if fails:
        emit("FAIL 名单：" + ", ".join(fails))
    return not fails


def main():
    ok = run()
    text = "\n".join(EMIT_LINES) + "\n"
    print(text, end="")
    if "--write" in sys.argv[1:]:
        if not ok:
            raise SystemExit("FAIL>0，拒绝 --write")
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"written {SUMMARY_REL}")
    elif "--check" in sys.argv[1:]:
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        got = hashlib.sha256(open(SUMMARY_REL, "rb").read()).hexdigest()
        print(f"runtime sha256={want}\nondisk  sha256={got}\n{'MATCH' if want == got else 'MISMATCH'}")
        raise SystemExit(0 if want == got else 1)


main()
