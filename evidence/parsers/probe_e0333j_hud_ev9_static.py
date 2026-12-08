#!/usr/bin/env python3
"""E-0333 增补（HUD-EV9）静态零桥探针：
  1. FUN_6f0faac0 六通道孤儿/死码定谳（E8/E9/dword/.reloc/近基址窗/前体封口）
  2. 'AUnP' 生成器虚调面（交叉 E-0278 BLIGHT-EV3 ⑧ / FUN_6f02f040 查表派发链）
  3. Data.h 0x8fc 类完整身份（FUN_6f66b840 -> FUN_6f682b00 -> vt 0x6fa4dcfc = .?AVCUnitDatabase@@，全局 [0x6fbec280]）
  4. Draw [ebp-0x1a0..] 基矩阵区头段装载源（0x6f95ac20=(1,0,0,0) 六连装 + 三处 lea 交 FUN_6f0e3970）
  5. FUN_6f0ba100 52 张宿主虚表全 RTTI 定名与槽位号（52/52 全部 slot26 = +0x68）
  6. FUN_6f0b8580 层循环体逐式（38 条 ret 0xc，CSimpleTop.cpp:0x8e，[this+0x874+layer*24] 槽）
  7. G4 四查询体同构遍历壳与内层四目标 + cls1 失败谓词全形 + 结果装配 0x6f3667d0..0x6f36683a
  8. FUN_6f090750 / FUN_6f0907f0 调用方无界检查（直传 [ebx+0x2c]）+ FUN_6f76d940 / FUN_6f770280 几何辅助体
  9. 勘误候选 K18 归属窗裁决复验（0x6fb66230 非全零 6 项 + 255B 查表 0x6f366850..0x6f36694E 末字节 0x02）
"""

from __future__ import annotations

import argparse
import hashlib
import os
import struct
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", ".local", "pylib"))
sys.stdout.reconfigure(encoding="utf-8")

from capstone import Cs, CS_ARCH_X86, CS_MODE_32

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0333j-hud-ev9-static.txt")
EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


class PEImage:
    def __init__(self, path: str) -> None:
        self.raw = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.raw).hexdigest()
        assert self.sha256 == EXPECTED_DLL_SHA256, f"Game.dll sha256 mismatch: {self.sha256}"
        pe_off = struct.unpack_from("<I", self.raw, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.raw, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.raw, pe_off + 20)[0]
        self.ib = struct.unpack_from("<I", self.raw, pe_off + 24 + 28)[0]
        self.dd_reloc_rva, self.dd_reloc_sz = struct.unpack_from("<II", self.raw, pe_off + 24 + 96 + 5 * 8)
        sec_off = pe_off + 24 + opt_sz
        self.secs: list[tuple[str, int, int, int, int]] = []
        for i in range(nsec):
            o = sec_off + i * 40
            nm = self.raw[o : o + 8].rstrip(b"\x00").decode("ascii", errors="replace")
            vsz, rva, rsz, ptr = struct.unpack_from("<IIII", self.raw, o + 8)
            self.secs.append((nm, self.ib + rva, vsz, ptr, rsz))

    def sec(self, name: str) -> tuple[str, int, int, int, int]:
        for s in self.secs:
            if s[0] == name:
                return s
        raise KeyError(name)

    def va2off(self, va: int) -> int:
        for _nm, sva, _vsz, ptr, rsz in self.secs:
            if sva <= va < sva + rsz:
                return ptr + (va - sva)
        raise ValueError(f"unmapped VA {va:#x}")

    def off2va(self, off: int) -> int | None:
        for _nm, sva, _vsz, ptr, rsz in self.secs:
            if ptr <= off < ptr + rsz:
                return sva + (off - ptr)
        return None

    def rd(self, va: int, n: int) -> bytes:
        o = self.va2off(va)
        return self.raw[o : o + n]

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.rd(va, 4))[0]

    def cstr(self, va: int) -> str:
        o = self.va2off(va)
        end = self.raw.index(b"\x00", o)
        return self.raw[o:end].decode("ascii", errors="replace")

    def rtti_name(self, vt_va: int) -> str | None:
        try:
            col = self.u32(vt_va - 4)
            if not (0x6F940000 <= col < 0x6FBC0000):
                return None
            td = self.u32(col + 12)
            if not (0x6F940000 <= td < 0x6FC00000):
                return None
            s = self.cstr(td + 8)
            return s if s.startswith(".?A") else None
        except Exception:
            return None

    def reloc_target_hits(self, target_va: int) -> list[int]:
        hits: list[int] = []
        off = self.va2off(self.ib + self.dd_reloc_rva)
        end = off + self.dd_reloc_sz
        while off + 8 <= end:
            page_rva, blk_sz = struct.unpack_from("<II", self.raw, off)
            if blk_sz < 8:
                break
            cnt = (blk_sz - 8) // 2
            for i in range(cnt):
                ent = struct.unpack_from("<H", self.raw, off + 8 + i * 2)[0]
                if (ent >> 12) == 3:  # IMAGE_REL_BASED_HIGHLOW
                    va = self.ib + page_rva + (ent & 0xFFF)
                    try:
                        if self.u32(va) == target_va:
                            hits.append(va)
                    except Exception:
                        pass
            off += blk_sz
        return hits


def run_probe() -> tuple[str, int, int]:
    pe = PEImage(DLL_PATH)
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    lines: list[str] = []
    passed = 0
    failed = 0

    def chk(cond: bool, label: str, detail: str = "") -> None:
        nonlocal passed, failed
        if cond:
            passed += 1
            lines.append(f"[PASS] {label}" + (f" :: {detail}" if detail else ""))
        else:
            failed += 1
            lines.append(f"[FAIL] {label}" + (f" :: {detail}" if detail else ""))

    def dis_until_ret(va: int, max_bytes: int = 512) -> list[tuple[int, str, str]]:
        out: list[tuple[int, str, str]] = []
        for ins in md.disasm(pe.rd(va, max_bytes), va):
            out.append((ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic in ("ret", "retn"):
                break
        return out

    lines.append("# E-0333 增补（HUD-EV9）静态零桥取证摘要")
    lines.append(f"target: Game.dll sha256={pe.sha256}")
    lines.append("")

    # ------------------------------------------------------------------
    # §1 FUN_6f0faac0 六通道孤儿/死码定谳
    # ------------------------------------------------------------------
    lines.append("## §1 FUN_6f0faac0 六通道静态孤儿定谳")
    ins_faac0 = dis_until_ret(0x6F0FAAC0, 16)
    chk(
        len(ins_faac0) == 2
        and ins_faac0[0][1] == "lea"
        and "0x598" in ins_faac0[0][2]
        and ins_faac0[1][1] == "ret",
        "S1.1 FUN_6f0faac0 两指令体",
        "; ".join(f"{a:#x}:{m} {o}".strip() for a, m, o in ins_faac0),
    )
    prev16 = pe.rd(0x6F0FAAB0, 16)
    chk(prev16[5] == 0xC3 and all(b == 0xCC for b in prev16[6:]), "S1.2 前体 ret+10xCC 封口", prev16.hex())

    t_sec = pe.sec(".text")
    t_raw = pe.raw[t_sec[3] : t_sec[3] + t_sec[4]]
    t_va = t_sec[1]
    e8e9_hits = []
    for i in range(len(t_raw) - 5):
        b = t_raw[i]
        if b in (0xE8, 0xE9):
            disp = struct.unpack_from("<i", t_raw, i + 1)[0]
            if ((t_va + i + 5 + disp) & 0xFFFFFFFF) == 0x6F0FAAC0:
                e8e9_hits.append((t_va + i, b))
    chk(len(e8e9_hits) == 0, "S1.3 E8/E9 相对跳调零命中", f"count={len(e8e9_hits)}")

    pat_dw = struct.pack("<I", 0x6F0FAAC0)
    dw_hits = []
    pos = 0
    while True:
        idx = pe.raw.find(pat_dw, pos)
        if idx == -1:
            break
        dw_hits.append(pe.off2va(idx))
        pos = idx + 1
    chk(len(dw_hits) == 0, "S1.4 全镜像 dword 零命中", f"count={len(dw_hits)}")

    reloc_hits = pe.reloc_target_hits(0x6F0FAAC0)
    chk(len(reloc_hits) == 0, "S1.5 .reloc HIGHLOW 零命中", f"count={len(reloc_hits)}")

    near_hits = 0
    for i in range(len(t_raw) - 4):
        v = struct.unpack_from("<I", t_raw, i)[0]
        if 0x6F0FA9C0 <= v < 0x6F0FAAC0:
            near_hits += 1
    chk(near_hits == 0, "S1.6 .text 近基址窗 [0x6f0fa9c0,0x6f0faac0) 零命中", f"count={near_hits}")
    lines.append("")

    # ------------------------------------------------------------------
    # §2 'AUnP' 生成器虚调面（交叉 E-0278 BLIGHT-EV3 ⑧ / FUN_6f02f040）
    # ------------------------------------------------------------------
    lines.append("## §2 'AUnP' 生成器虚调面（交叉 E-0278）")
    aunp_vt = 0x6FA175E4
    chk(
        pe.rtti_name(aunp_vt) == ".?AV?$InstanceGenerator@VCAbilityUpgradeInProgress@@@@",
        "S2.1 'AUnP' 工厂 RTTI 复验",
        str(pe.rtti_name(aunp_vt)),
    )
    chk(pe.u32(aunp_vt) == 0x6F575180, "S2.2 工厂 slot0=0x6f575180 create", hex(pe.u32(aunp_vt)))
    ins_f040 = list(md.disasm(pe.rd(0x6F02F040, 0x30), 0x6F02F040))
    chk(
        any(ins.mnemonic == "mov" and "0x6fbb82bc" in ins.op_str for ins in ins_f040),
        "S2.3 Agile 查表派发体 FUN_6f02f040 读全局表 [0x6fbb82bc]",
        "站 0x6f02f04e",
    )
    lines.append("")

    # ------------------------------------------------------------------
    # §3 Data.h 0x8fc 类完整身份
    # ------------------------------------------------------------------
    lines.append("## §3 Data.h 0x8fc 类完整身份")
    chk(
        pe.cstr(0x6F966118).endswith("ui\\../Data.h"),
        "S3.1 FUN_6f66b840 分配源路径串 0x6f966118",
        pe.cstr(0x6F966118),
    )
    ins_b840 = list(md.disasm(pe.rd(0x6F66B840, 0xA0), 0x6F66B840))
    chk(
        any(ins.address == 0x6F66B880 and ins.mnemonic == "push" and ins.op_str == "0x8fc" for ins in ins_b840),
        "S3.2 分配大小 0x8fc 站 0x6f66b880",
    )
    chk(
        any(ins.address == 0x6F66B89F and ins.mnemonic == "call" and ins.op_str == "0x6f682b00" for ins in ins_b840),
        "S3.3 ctor 调用站 0x6f66b89f -> FUN_6f682b00",
    )
    chk(
        any(ins.address == 0x6F66B8C4 and ins.mnemonic == "mov" and "0x6fbec280" in ins.op_str for ins in ins_b840),
        "S3.4 全局实例槽写站 0x6f66b8c4 -> [0x6fbec280]",
    )
    ins_2b00 = list(md.disasm(pe.rd(0x6F682B00, 0x20), 0x6F682B00))
    chk(
        any(ins.address == 0x6F682B15 and ins.mnemonic == "mov" and "0x6fa4dcfc" in ins.op_str for ins in ins_2b00),
        "S3.5 ctor 写虚表 0x6fa4dcfc 站 0x6f682b15",
    )
    udb_rtti = pe.rtti_name(0x6FA4DCFC)
    chk(udb_rtti == ".?AVCUnitDatabase@@", "S3.6 虚表 0x6fa4dcfc RTTI 定名", str(udb_rtti))
    slk_strs = [pe.cstr(va) for va in (0x6FA4AF94, 0x6FA4AFA8, 0x6FA4AFBC, 0x6F98090C)]
    chk(
        slk_strs == ["units\\UnitBalance", "units\\UnitWeapons", "units\\UnitAbilities", "units\\unitUI"],
        "S3.7 四张单位 SLK 表装载串",
        ", ".join(slk_strs),
    )
    lines.append("")

    # ------------------------------------------------------------------
    # §4 Draw [ebp-0x1a0..] 基矩阵区头段装载源
    # ------------------------------------------------------------------
    lines.append("## §4 Draw [ebp-0x1a0..] 基矩阵区头段装载源")
    c_ac20 = struct.unpack("<4f", pe.rd(0x6F95AC20, 16))
    chk(c_ac20 == (1.0, 0.0, 0.0, 0.0), "S4.1 .rdata 常量 0x6f95ac20=(1.0,0.0,0.0,0.0)", str(c_ac20))
    ins_draw_hd = list(md.disasm(pe.rd(0x6F3A315B, 0x5B), 0x6F3A315B))
    movaps_sites = [ins.address for ins in ins_draw_hd if ins.mnemonic == "movaps" and "0x6f95ac20" in ins.op_str]
    chk(
        movaps_sites == [0x6F3A315B, 0x6F3A316F, 0x6F3A317D, 0x6F3A318B, 0x6F3A3199, 0x6F3A31A7],
        "S4.2 六次 movaps xmm0,[0x6f95ac20] 全站",
        ", ".join(hex(a) for a in movaps_sites),
    )
    lea_sites = [0x6F3A3228, 0x6F3A34AA, 0x6F3A3AA9]
    for idx, site in enumerate(lea_sites, 1):
        ins_pair = list(md.disasm(pe.rd(site, 16), site))
        chk(
            ins_pair[0].mnemonic == "lea" and "[ebp - 0x1a0]" in ins_pair[0].op_str,
            f"S4.{2+idx} lea ecx,[ebp-0x1a0] 站 {site:#x}",
            f"next={ins_pair[1].address:#x}:{ins_pair[1].mnemonic} {ins_pair[1].op_str}",
        )
    lines.append("")

    # ------------------------------------------------------------------
    # §5 FUN_6f0ba100 52 张宿主虚表逐类身份与槽位号
    # ------------------------------------------------------------------
    lines.append("## §5 FUN_6f0ba100 52 张宿主虚表全 RTTI 定名与槽位号")
    r_sec = pe.sec(".rdata")
    r_raw = pe.raw[r_sec[3] : r_sec[3] + r_sec[4]]
    r_va = r_sec[1]
    pat_ba100 = struct.pack("<I", 0x6F0BA100)
    vt_rows: list[tuple[int, int, int, str]] = []
    pos = 0
    while True:
        idx = r_raw.find(pat_ba100, pos)
        if idx == -1:
            break
        if idx % 4 == 0:
            slot_va = r_va + idx
            for slot in range(0, 128):
                cand_vt = slot_va - slot * 4
                nm = pe.rtti_name(cand_vt)
                if nm:
                    vt_rows.append((slot_va, cand_vt, slot, nm))
                    break
        pos = idx + 4
    chk(len(vt_rows) == 52, "S5.1 .rdata 52/52 虚表全部 RTTI 命名", f"count={len(vt_rows)}")
    unique_slots = sorted({r[2] for r in vt_rows})
    chk(unique_slots == [26], "S5.2 全部 52 张虚表统一为 slot26 (+0x68)", f"slots={unique_slots}")
    lines.append("  [52 张虚表全清单]")
    for slot_va, vt_va, slot, nm in vt_rows:
        lines.append(f"  - slot_va={slot_va:#010x} vt={vt_va:#010x} slot={slot} rtti={nm}")
    lines.append("")

    # ------------------------------------------------------------------
    # §6 FUN_6f0b8580 层循环体逐式
    # ------------------------------------------------------------------
    lines.append("## §6 FUN_6f0b8580 层循环体逐式")
    ins_b8580 = dis_until_ret(0x6F0B8580, 0x80)
    chk(len(ins_b8580) == 40 and ins_b8580[-1] == (0x6F0B85E7, "ret", "0xc"), "S6.1 FUN_6f0b8580 40 条 ret 0xc", f"len={len(ins_b8580)}")
    chk(pe.cstr(0x6F95C874) == "CSimpleTop.cpp", "S6.2 分配源串 0x6f95c874=CSimpleTop.cpp", pe.cstr(0x6F95C874))
    chk(
        any(a == 0x6F0B8596 and m == "add" and o == "ecx, 0x874" for a, m, o in ins_b8580),
        "S6.3 层槽基址 +0x874 (stride 24)",
    )
    chk(
        any(a == 0x6F0B85CF and m == "call" and o == "0x6f0b7670" for a, m, o in ins_b8580),
        "S6.4 入队调用 FUN_6f0b7670 站 0x6f0b85cf",
    )
    chk(
        any(a == 0x6F0B85DC and m == "call" and o == "0x6f0b74c0" for a, m, o in ins_b8580),
        "S6.5 原空激活调用 FUN_6f0b74c0 站 0x6f0b85dc",
    )
    lines.append("")

    # ------------------------------------------------------------------
    # §7 G4 四查询体 + cls1 失败谓词全形 + 结果装配
    # ------------------------------------------------------------------
    lines.append("## §7 G4 四查询体 + cls1 失败谓词 + 结果装配")
    q_expected = [
        (0x6F2760D0, 0x6F680620),
        (0x6F2762B0, 0x6F680830),
        (0x6F276210, 0x6F680780),
        (0x6F276170, 0x6F6806D0),
    ]
    for i, (fn, inner) in enumerate(q_expected, 1):
        ins_q = dis_until_ret(fn, 0xA0)
        calls = [int(o, 16) for _a, m, o in ins_q if m == "call" and o.startswith("0x")]
        chk(
            calls == [0x6F359D40, inner, 0x6F358930],
            f"S7.{i} {fn:#x} 同构壳调用序列",
            " -> ".join(hex(c) for c in calls),
        )
    ins_cls1 = list(md.disasm(pe.rd(0x6F366463, 0x38), 0x6F366463))
    chk(
        any(ins.address == 0x6F366476 and "0x4c], 4" in ins.op_str for ins in ins_cls1)
        and any(ins.address == 0x6F366481 and "0xdd" in ins.op_str for ins in ins_cls1)
        and any(ins.address == 0x6F36648C and "0x38], 1" in ins.op_str for ins in ins_cls1),
        "S7.5 cls1 失败谓词全形 (selector==4->cls3; result!=0xdd->cls3; 仅 selector==6&&result==0xdd->[esp+0x38]=1 落穿 cls0)",
    )
    ins_res = dis_until_ret(0x6F3667F7, 0x45)
    chk(
        any(a == 0x6F3667FB and m == "setne" for a, m, _o in ins_res)
        and any(a == 0x6F366817 and m == "cmovne" for a, m, _o in ins_res)
        and any(a == 0x6F366823 and "esi + 8" in o for a, m, o in ins_res),
        "S7.6 结果装配尾段 0x6f3667f7..0x6f36683a 复验",
    )
    lines.append("")

    # ------------------------------------------------------------------
    # §8 调用方界检查与几何辅助体
    # ------------------------------------------------------------------
    lines.append("## §8 FUN_6f090750/6f0907f0 界检查 + 几何辅助体")
    for idx, (fn, finder) in enumerate([(0x6F090750, "0x6f090e30"), (0x6F0907F0, "0x6f090e90")], 1):
        ins_f = list(md.disasm(pe.rd(fn, 0x50), fn))
        has_load = any(ins.mnemonic == "mov" and "[ebx + 0x2c]" in ins.op_str for ins in ins_f)
        has_call = any(ins.mnemonic == "call" and ins.op_str == finder for ins in ins_f)
        has_cmp = any(ins.mnemonic == "cmp" for ins in ins_f)
        chk(
            has_load and has_call and not has_cmp,
            f"S8.{idx} {fn:#x} 直传 [ebx+0x2c] 入 {finder}（本体无界检查）",
        )
    ins_d940 = dis_until_ret(0x6F76D940, 0x20)
    chk(
        len(ins_d940) == 8 and any(m == "movdqu" and "0xc4" in o for _a, m, o in ins_d940),
        "S8.3 FUN_6f76d940 8 条（拷 [terrain+0xc4] 16B 世界边界）",
        f"len={len(ins_d940)}",
    )
    ins_0280 = list(md.disasm(pe.rd(0x6F770280, 0x50), 0x6F770280))
    chk(
        any(ins.mnemonic == "call" and ins.op_str == "0x6f771060" for ins in ins_0280)
        and any(ins.mnemonic == "call" and ins.op_str == "0x6f72c850" for ins in ins_0280),
        "S8.4 FUN_6f770280 入口（地形单例 0x6f771060 -> 0x6f72c850 射线检测）",
    )
    lines.append("")

    # ------------------------------------------------------------------
    # §9 勘误候选 K18 归属窗裁决复验
    # ------------------------------------------------------------------
    lines.append("## §9 勘误候选 K18 归属窗裁决复验")
    t230 = [pe.u32(0x6FB66230 + i * 4) for i in range(8)]
    t248 = [pe.u32(0x6FB66248 + i * 4) for i in range(2)]
    chk(
        t230 == [0, 0x6F0A1760, 0, 0x6F08E670, 0x6F08ECB0, 0x6F08ED40, 0x6F08EDD0, 0x6F08E700],
        "S9.1 K18-① 0x6fb66230[0..7] 非全零（6 项非零）",
        ", ".join(hex(x) for x in t230),
    )
    chk(
        t230[6] == t248[0] and t230[7] == t248[1],
        "S9.2 K18-① 0x6fb66230[6..7] 与 0x6fb66248[0..1] 同目",
        f"{hex(t248[0])}, {hex(t248[1])}",
    )
    tbl255 = pe.rd(0x6F366850, 255)
    hist = dict(sorted(Counter(tbl255).items()))
    chk(
        len(tbl255) == 255 and tbl255[254] == 2 and hist == {0: 1, 1: 2, 2: 1, 3: 251},
        "S9.3 K18-② 查表 0x6f366850..0x6f36694E 有效 255B（末字节 0x02）",
        f"hist={hist}",
    )
    lines.append("")
    lines.append(f"SUMMARY: passed={passed} failed={failed}")
    return "\n".join(lines) + "\n", passed, failed


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    text, passed, failed = run_probe()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"HUD-EV9 static probe: passed={passed} failed={failed} bytes={len(text.encode('utf-8'))} sha256={sha}")
    if failed:
        for l in text.splitlines():
            if l.startswith("[FAIL]"):
                print(l)
        return 1
    if args.write:
        with open(OUT_PATH, "wb") as f:
            f.write(text.encode("utf-8"))
        print(f"wrote {OUT_PATH}")
    if args.check:
        cur = open(OUT_PATH, "rb").read().decode("utf-8")
        if cur != text:
            print("CHECK MISMATCH")
            return 2
        print("CHECK MATCH")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
