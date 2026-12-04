#!/usr/bin/env python3
"""probe_e0328_e0314_remain7_static.py — 其余 7 名 TableUnsupported native ＋ Q4 地址冲突终裁 静态取证探针（零桥）

窗口：REMAIN7-EV 纯取证窗（对局线 TR-BATTLE，2026-12-04）
覆盖：
  §0 身份与 JassRegisterNative 主块（0x6f1e9a50）× native_table.rs 机械对齐
  §1 Q1 事件读取三名（E-0328 U-M11）：GetAttacker@0x6f1e16b0、GetRescuer@0x6f1e4630、GetConstructedStructure@0x6f1e1d90
     ＋底层读原语 0x6f668640/0x6f248390/0x6f044150/0x6f26b670/0x6f2651d0 ＋六座发射站写偏移 ＋E-0269 对照
  §2 Q2 枚举包装两名（E-0328 U-M9）：ForceEnumAllies@0x6f1e0d10、ForceEnumEnemies@0x6f1e0d50
     → 0x6f210c20/0x6f210cb0 → 0x6f211290 → 0x6f1c4fe0（方向性与 filter 先行顺序钉死）
  §3 Q3 水面两名（E-0314 增补）：SetWaterBaseColor@0x6f1f7d60、SetWaterDeforms@0x6f1f7da0
     → 0x6f76f890/0x6f73d9d0（+0x324）与 0x6f76f8a0（+0x73c）＋CTerrain::ctor 默认值 ＋双通道写站负结论
  §4 Q4 地址冲突终裁：StringHash（0x6f1f8470 vs 0x6f1f8450）、S2I（0x6f1f33c0 vs 0x6f1f3390）
     ＋连带 ForceEnumAllies/Enemies（0x6f1e0d10/0x6f1e0d50 vs e0328 行 99 0x6f1e0f40/0x6f1e0fc0）

用法：
  python -I evidence/parsers/probe_e0328_e0314_remain7_static.py [--write] [--check]
"""

import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))

GAME_DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM_DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
NATIVE_TABLE_PATH = os.path.join(ROOT, "crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0328-e0314-remain7-static.txt")

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_STORM_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"


class PeImage:
    def __init__(self, path):
        self.path = path
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        e = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e + 6)[0]
        optsz = struct.unpack_from("<H", self.data, e + 20)[0]
        self.base = struct.unpack_from("<I", self.data, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = self.data[tbl + 40 * i : tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.iat = self._build_iat(e)

    def va2off(self, va):
        for _, sva, vs, raw, rs in self.secs:
            if sva <= va < sva + min(vs, rs):
                return raw + (va - sva)
        return None

    def read_bytes(self, va, n):
        off = self.va2off(va)
        return self.data[off : off + n] if off is not None else b""

    def r32(self, va):
        b = self.read_bytes(va, 4)
        return struct.unpack("<I", b)[0] if len(b) == 4 else None

    def read_cstr(self, va):
        off = self.va2off(va)
        if off is None:
            return None
        end = self.data.find(b"\0", off, off + 256)
        return self.data[off:end].decode("ascii", "replace") if end >= 0 else None

    def _build_iat(self, e):
        imp_rva = struct.unpack_from("<I", self.data, e + 24 + 96 + 8)[0]
        out = {}
        if not imp_rva:
            return out
        off = self.va2off(self.base + imp_rva)
        while off is not None:
            orig_first, _, _, name_rva, first_thunk = struct.unpack_from("<IIIII", self.data, off)
            if not name_rva and not first_thunk:
                break
            dll = self.read_cstr(self.base + name_rva)
            t_off = self.va2off(self.base + (orig_first or first_thunk))
            idx = 0
            while True:
                val = struct.unpack_from("<I", self.data, t_off + idx * 4)[0]
                if val == 0:
                    break
                slot_va = self.base + first_thunk + idx * 4
                if val & 0x80000000:
                    out[slot_va] = f"{dll}!#{val & 0xFFFF}"
                else:
                    out[slot_va] = f"{dll}!{self.read_cstr(self.base + val + 2)}"
                idx += 1
            off += 20
        return out

    def sec_slice(self, sec_name):
        for name, sva, vs, raw, rs in self.secs:
            if name == sec_name:
                sz = min(vs, rs)
                return sva, raw, self.data[raw : raw + sz]
        raise KeyError(sec_name)

    def insn_at(self, va):
        buf = self.read_bytes(va, 16)
        for ins in self.md.disasm(buf, va):
            return f"{ins.mnemonic} {ins.op_str}".strip()
        return "<invalid>"

    def disasm_func(self, va, max_bytes=1024):
        off = self.va2off(va)
        code = self.data[off : off + max_bytes]
        out = []
        for ins in self.md.disasm(code, va):
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, ins.bytes.hex()))
            nxt = ins.address - va + ins.size
            if ins.mnemonic in ("ret", "jmp") and nxt < len(code):
                if code[nxt : nxt + 1] == b"\xcc":
                    break
                if nxt + 3 <= len(code) and code[nxt : nxt + 3] == b"\x55\x8b\xec":
                    break
        return out


def parse_native_table(path):
    txt = open(path, "r", encoding="utf-8").read()
    # Match n("Name", "sig", 0x6f..., bool)
    pat = re.compile(r'n\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(0x[0-9a-fA-F_]+)\s*,', re.S)
    res = {}
    for m in pat.finditer(txt):
        res[m.group(1)] = (m.group(2), int(m.group(3).replace("_", ""), 16))
    return res


def scan_main_register_block(pe):
    reg_start, reg_end = 0x6F1E9A50, 0x6F1EF600
    buf = pe.read_bytes(reg_start, reg_end - reg_start)
    insns = list(pe.md.disasm(buf, reg_start))
    reg = {}
    for idx, ins in enumerate(insns):
        if ins.mnemonic == "call" and ins.op_str == "0x6f7e3710":
            fn_va = name_va = sig_va = None
            for k in range(max(0, idx - 8), idx):
                p = insns[k]
                if p.mnemonic == "mov" and p.op_str.startswith("ecx, 0x"):
                    fn_va = int(p.op_str.split("0x")[1], 16)
                elif p.mnemonic == "mov" and p.op_str.startswith("edx, 0x"):
                    name_va = int(p.op_str.split("0x")[1], 16)
                elif p.mnemonic == "push" and p.op_str.startswith("0x"):
                    sig_va = int(p.op_str.split("0x")[1], 16)
            nm = pe.read_cstr(name_va) if name_va else None
            sg = pe.read_cstr(sig_va) if sig_va else None
            if nm:
                reg[nm] = (sg, fn_va, ins.address)
    return reg


def find_rel32_callers(pe, target_va):
    t_va, _, tbuf = pe.sec_slice(".text")
    t_sz = len(tbuf)
    hits = []
    for pos in range(t_sz - 5):
        b = tbuf[pos]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", tbuf, pos + 1)[0]
            if (t_va + pos + 5 + rel) & 0xFFFFFFFF == target_va:
                hits.append((t_va + pos, "call" if b == 0xE8 else "jmp"))
    return hits


def scan_disp_in_range(pe, start_va, end_va, disp):
    pat = struct.pack("<I", disp)
    s_off = pe.va2off(start_va)
    e_off = pe.va2off(end_va)
    buf = pe.data[s_off:e_off]
    hits = []
    pos = 0
    while True:
        idx = buf.find(pat, pos)
        if idx < 0:
            break
        hit_va = start_va + idx
        fn_p = pe.data.rfind(b"\xcc\x55\x8b\xec", max(0, s_off + idx - 0x4000), s_off + idx)
        fn_va = (start_va - s_off) + (fn_p + 1) if fn_p >= 0 else 0
        d_start = max(fn_va, hit_va - 16) if fn_va else hit_va - 16
        d_off = pe.va2off(d_start)
        for ins in pe.md.disasm(pe.data[d_off : d_off + 40], d_start):
            if ins.address <= hit_va < ins.address + ins.size:
                if f"0x{disp:x}" in ins.op_str:
                    hits.append((fn_va, ins.address, f"{ins.mnemonic} {ins.op_str}"))
                break
        pos = idx + 1
    return hits


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    pe = PeImage(GAME_DLL_PATH)
    storm_sha = hashlib.sha256(open(STORM_DLL_PATH, "rb").read()).hexdigest()
    ntbl = parse_native_table(NATIVE_TABLE_PATH)
    reg = scan_main_register_block(pe)

    checks = []
    lines = []

    def chk(tag, cond, detail=""):
        checks.append((tag, bool(cond), detail))

    def pin_insn(tag, va, expected):
        got = pe.insn_at(va)
        chk(tag, got == expected, f"0x{va:08x}: got={got!r} exp={expected!r}")

    lines.append("# E-0328 增补（U-M9/U-M11/Q4）＋ E-0314 增补（水面两名）静态取证摘要（零桥 Capstone）")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    lines.append(f"Storm.dll sha256: {storm_sha}")
    chk("id_game_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)
    chk("id_storm_sha256", storm_sha == EXPECTED_STORM_SHA256, storm_sha)
    chk("reg_block_count", len(reg) == 1167, f"count={len(reg)}")

    # ------------------------------------------------------------------
    # §0 主注册块 × native_table.rs 机械对齐
    # ------------------------------------------------------------------
    lines.append("\n## §0 主注册块（0x6f1e9a50）× native_table.rs 机械对齐")
    expected_natives = [
        ("GetAttacker", "()Hunit;", 0x6F1E16B0),
        ("GetRescuer", "()Hunit;", 0x6F1E4630),
        ("GetConstructedStructure", "()Hunit;", 0x6F1E1D90),
        ("ForceEnumAllies", "(Hforce;Hplayer;Hboolexpr;)V", 0x6F1E0D10),
        ("ForceEnumEnemies", "(Hforce;Hplayer;Hboolexpr;)V", 0x6F1E0D50),
        ("SetWaterBaseColor", "(IIII)V", 0x6F1F7D60),
        ("SetWaterDeforms", "(B)V", 0x6F1F7DA0),
        ("StringHash", "(S)I", 0x6F1F8470),
        ("S2I", "(S)I", 0x6F1F33C0),
        # 对照组
        ("GetTriggerUnit", "()Hunit;", 0x6F1E5E10),
        ("GetDyingUnit", "()Hunit;", 0x6F1E2110),
        ("GetKillingUnit", "()Hunit;", 0x6F1E2DC0),
        ("GetConstructingStructure", "()Hunit;", 0x6F1E1DB0),
        ("GetCancelledStructure", "()Hunit;", 0x6F1E1BA0),
        ("ForceEnumPlayers", "(Hforce;Hboolexpr;)V", 0x6F1E0D90),
        ("ForceEnumPlayersCounted", "(Hforce;Hboolexpr;I)V", 0x6F1E0DC0),
        ("IsPlayerAlly", "(Hplayer;Hplayer;)B", 0x6F1E8040),
        ("IsPlayerEnemy", "(Hplayer;Hplayer;)B", 0x6F1E8090),
        ("StringCase", "(SB)S", 0x6F1F83E0),
        ("ReviveHeroLoc", "(Hunit;Hlocation;B)B", 0x6F1F3380),
        ("ForceUICancel", "()V", 0x6F1E0E80),
    ]
    for nm, exp_sig, exp_va in expected_natives:
        r_sig, r_va, r_site = reg.get(nm, (None, None, None))
        t_sig, t_va = ntbl.get(nm, (None, None))
        ok = (r_sig == exp_sig and r_va == exp_va and t_sig == exp_sig and t_va == exp_va)
        chk(f"align_{nm}", ok, f"reg=({r_sig},{hex(r_va) if r_va else None}) tbl=({t_sig},{hex(t_va) if t_va else None})")
        lines.append(f"  {nm:<26s} sig={r_sig:<30s} fn=0x{r_va:08x} reg_site=0x{r_site:08x} table_match={t_va == r_va}")

    # ------------------------------------------------------------------
    # §1 Q1 事件读取三名（GetAttacker / GetRescuer / GetConstructedStructure）
    # ------------------------------------------------------------------
    lines.append("\n## §1 Q1 事件读取三名（E-0328 U-M11）＋ E-0269 对照")
    # GetAttacker @ 0x6f1e16b0
    pin_insn("q1_atk_slot4", 0x6F1E16B0, "call 0x6f1e5db0")
    pin_insn("q1_atk_slot4_nz", 0x6F1E16B7, "jne 0x6f1e16ba")
    pin_insn("q1_atk_evtid", 0x6F1E16BA, "call 0x6f1e5d90")
    pin_insn("q1_atk_add_base", 0x6F1E16BF, "add eax, 0x80200")
    pin_insn("q1_atk_key_player", 0x6F1E16C5, "sub eax, 0x80212")
    pin_insn("q1_atk_key_unit", 0x6F1E16CC, "sub eax, 0x2c")  # 0x80212 + 0x2c = 0x8023e
    pin_insn("q1_atk_unit_data", 0x6F1E16D5, "call 0x6f1e5d70")
    pin_insn("q1_atk_unit_get", 0x6F1E16DC, "call 0x6f668640")
    pin_insn("q1_atk_ply_data", 0x6F1E16E3, "call 0x6f1e5d70")
    pin_insn("q1_atk_ply_get", 0x6F1E16EA, "call 0x6f248390")
    pin_insn("q1_atk_reg_handle", 0x6F1E1701, "call 0x6f2651d0")

    # GetRescuer @ 0x6f1e4630
    pin_insn("q1_rsc_slot4", 0x6F1E4630, "call 0x6f1e5db0")
    pin_insn("q1_rsc_slot4_nz", 0x6F1E4637, "jne 0x6f1e463a")
    pin_insn("q1_rsc_evtid", 0x6F1E463A, "call 0x6f1e5d90")
    pin_insn("q1_rsc_add_base", 0x6F1E463F, "add eax, 0x80200")
    pin_insn("q1_rsc_key_player", 0x6F1E4645, "sub eax, 0x80213")
    pin_insn("q1_rsc_key_unit", 0x6F1E464C, "sub eax, 0x2c")  # 0x80213 + 0x2c = 0x8023f
    pin_insn("q1_rsc_unit_data", 0x6F1E4655, "call 0x6f1e5d70")
    pin_insn("q1_rsc_unit_get", 0x6F1E465C, "call 0x6f668640")
    pin_insn("q1_rsc_ply_data", 0x6F1E4663, "call 0x6f1e5d70")
    pin_insn("q1_rsc_ply_get", 0x6F1E466A, "call 0x6f248390")
    pin_insn("q1_rsc_reg_handle", 0x6F1E4681, "call 0x6f2651d0")

    # GetConstructedStructure @ 0x6f1e1d90
    pin_insn("q1_cst_evtid", 0x6F1E1D90, "call 0x6f1e5d90")
    pin_insn("q1_cst_add_base", 0x6F1E1D95, "add eax, 0x80200")
    pin_insn("q1_cst_key_player", 0x6F1E1D9A, "sub eax, 0x8021c")
    pin_insn("q1_cst_key_unit", 0x6F1E1DA1, "sub eax, 0x25")  # 0x8021c + 0x25 = 0x80241
    pin_insn("q1_cst_tail_trigunit", 0x6F1E1DA9, "jmp 0x6f1e5e10")

    # E-0269 对照：三名同样尾跳 0x6f1e5e10 (GetTriggerUnit)
    pin_insn("q1_ref_dying_tail", 0x6F1E2129, "jmp 0x6f1e5e10")
    pin_insn("q1_ref_constructing_tail", 0x6F1E1DC4, "jmp 0x6f1e5e10")
    pin_insn("q1_ref_cancelled_tail", 0x6F1E1BB9, "jmp 0x6f1e5e10")
    pin_insn("q1_ref_killing_nullcheck_u", 0x6F1E2DDC, "test eax, eax")
    pin_insn("q1_ref_killing_unit_get", 0x6F1E2DE2, "call 0x6f668640")
    pin_insn("q1_ref_killing_ply_get", 0x6F1E2DF8, "call 0x6f248390")

    # Ctx 槽读与底层 CAgentPtr 解析
    pin_insn("q1_slot0_push", 0x6F1E5E1B, "push 0")
    pin_insn("q1_slot4_push", 0x6F1E5DBB, "push 4")
    pin_insn("q1_slot5_push", 0x6F1E5D7B, "push 5")
    pin_insn("q1_slot6_push", 0x6F1E5D9B, "push 6")
    pin_insn("q1_unit_off2c", 0x6F668643, "add ecx, 0x2c")
    pin_insn("q1_unit_off30", 0x6F668640, "mov eax, dword ptr [ecx + 0x30]")
    pin_insn("q1_unit_sentinel", 0x6F668648, "cmp eax, -1")
    pin_insn("q1_unit_resolve", 0x6F668650, "jmp 0x6f044150")
    pin_insn("q1_ply_off38", 0x6F248393, "add ecx, 0x38")
    pin_insn("q1_ply_off3c", 0x6F248390, "mov eax, dword ptr [ecx + 0x3c]")
    pin_insn("q1_ply_sentinel", 0x6F248398, "cmp eax, -1")
    pin_insn("q1_ply_resolve", 0x6F2483A0, "jmp 0x6f044150")
    pin_insn("q1_agentptr_live", 0x6F04415E, "cmp dword ptr [eax + 0x20], 0")
    pin_insn("q1_agentptr_deref", 0x6F044164, "mov eax, dword ptr [eax + 0x54]")
    pin_insn("q1_reg_null_gate", 0x6F2651DC, "test ebx, ebx")
    pin_insn("q1_reg_agl_tag", 0x6F2651FB, "cmp dword ptr [eax + 0xc], 0x2b61676c")
    pin_insn("q1_reg_agl_live", 0x6F26520D, "cmp dword ptr [ecx + 0x20], 0")
    pin_insn("q1_reg_ret0", 0x6F265307, "xor eax, eax")

    # 发射站写偏移钉
    pin_insn("q1_emit_u_atk_set2c", 0x6F65DC74, "call 0x6f67b560")
    pin_insn("q1_emit_u_rsc_set2c", 0x6F65EDE4, "call 0x6f67b560")
    pin_insn("q1_set2c_w1", 0x6F67B58F, "mov dword ptr [esi + 0x2c], eax")
    pin_insn("q1_set2c_w2", 0x6F67B595, "mov dword ptr [esi + 0x30], eax")
    pin_insn("q1_emit_p_atk_set38", 0x6F242A2E, "call 0x6f24d000")
    pin_insn("q1_emit_p_rsc_set38", 0x6F243A78, "call 0x6f24d000")
    pin_insn("q1_set38_w1", 0x6F24D02F, "mov dword ptr [esi + 0x38], eax")
    pin_insn("q1_set38_w2", 0x6F24D035, "mov dword ptr [esi + 0x3c], eax")
    pin_insn("q1_emit_p_cst_key", 0x6F242D43, "push 0x8021c")
    pin_insn("q1_emit_u_cst_key", 0x6F65DFB9, "push 0x80241")

    lines.append("  GetAttacker@0x6f1e16b0: 槽4(0x6f1e5db0)非空门 → 槽6+0x80200∈{0x80212→0x6f248390([+0x38/+0x3c]), 0x8023e→0x6f668640([+0x2c/+0x30])} → 0x6f2651d0(unit,0)")
    lines.append("  GetRescuer@0x6f1e4630:  槽4(0x6f1e5db0)非空门 → 槽6+0x80200∈{0x80213→0x6f248390([+0x38/+0x3c]), 0x8023f→0x6f668640([+0x2c/+0x30])} → 0x6f2651d0(unit,0)")
    lines.append("  GetConstructedStructure@0x6f1e1d90: 无槽4门 → 槽6+0x80200∈{0x8021c, 0x80241} → 尾跳 GetTriggerUnit@0x6f1e5e10(槽0)")
    lines.append("  对照 E-0269: GetDyingUnit/GetConstructingStructure/GetCancelledStructure 皆尾跳 0x6f1e5e10(非 0x6f1e4e5f)；GetKillingUnit 读体同对但判槽5空、无槽4门")

    # ------------------------------------------------------------------
    # §2 Q2 枚举包装两名（ForceEnumAllies / ForceEnumEnemies）
    # ------------------------------------------------------------------
    lines.append("\n## §2 Q2 枚举包装两名（E-0328 U-M9：0x6f1e0d10/0x6f1e0d50 → 0x6f210c20/0x6f210cb0 → 0x6f211290）")
    pin_insn("q2_ally_force_res", 0x6F1E0D17, "call 0x6f1cf750")
    pin_insn("q2_ally_ply_res", 0x6F1E0D26, "call 0x6f1d03d0")
    pin_insn("q2_ally_ply_null_ret", 0x6F1E0D2F, "je 0x6f1e0d42")
    pin_insn("q2_ally_flt_res", 0x6F1E0D34, "call 0x6f1cec10")
    pin_insn("q2_ally_core", 0x6F1E0D3D, "call 0x6f210c20")
    pin_insn("q2_enemy_force_res", 0x6F1E0D57, "call 0x6f1cf750")
    pin_insn("q2_enemy_ply_res", 0x6F1E0D66, "call 0x6f1d03d0")
    pin_insn("q2_enemy_ply_null_ret", 0x6F1E0D6F, "je 0x6f1e0d82")
    pin_insn("q2_enemy_flt_res", 0x6F1E0D74, "call 0x6f1cec10")
    pin_insn("q2_enemy_core", 0x6F1E0D7D, "call 0x6f210cb0")

    # 中间体 0x6f210c20 / 0x6f210cb0
    pin_insn("q2_c20_type_ply", 0x6F210C2F, "call 0x6f248010")
    pin_insn("q2_ply_4cc", 0x6F248010, "mov eax, 0x2b706c79")  # '+ply'
    pin_insn("q2_c20_store_3c", 0x6F210C6F, "mov dword ptr [ebx + 0x3c], esi")
    pin_insn("q2_c20_mode1", 0x6F210C72, "push 1")
    pin_insn("q2_c20_limit_neg1", 0x6F210C74, "push -1")
    pin_insn("q2_c20_call_enum", 0x6F210C7B, "call 0x6f211290")
    pin_insn("q2_c20_clear_3c", 0x6F210C90, "mov dword ptr [ebx + 0x3c], 0")
    pin_insn("q2_cb0_mode2", 0x6F210D02, "push 2")
    pin_insn("q2_cb0_limit_neg1", 0x6F210D04, "push -1")
    pin_insn("q2_cb0_call_enum", 0x6F210D0B, "call 0x6f211290")
    pin_insn("q2_cb0_clear_3c", 0x6F210D20, "mov dword ptr [ebx + 0x3c], 0")

    # 核心体 0x6f211290
    pin_insn("q2_core_clear_mask", 0x6F2112A0, "call 0x6f039900")
    pin_insn("q2_core_bexp_id", 0x6F1E2AE0, "mov eax, 0x62457870")  # 'bExp'
    pin_insn("q2_core_ref_slot", 0x6F211309, "movzx eax, byte ptr [eax + 0x30]")
    pin_insn("q2_core_limit_u", 0x6F21132B, "jae 0x6f2113fd")
    pin_insn("q2_core_slot_state", 0x6F211343, "cmp dword ptr [esi + 0x270], 0")
    pin_insn("q2_core_push_slot8", 0x6F21135B, "push 8")
    pin_insn("q2_core_eval_vt78", 0x6F211370, "call dword ptr [eax + 0x78]")
    pin_insn("q2_core_pop_slot8", 0x6F211385, "push 8")
    pin_insn("q2_core_mode_after_flt", 0x6F21138C, "mov eax, dword ptr [ebp + 0x10]")
    pin_insn("q2_core_enemy_arg1_ref", 0x6F21139A, "push dword ptr [ebp - 4]")
    pin_insn("q2_core_enemy_arg0_cand", 0x6F2113A0, "push edi")
    pin_insn("q2_core_enemy_call", 0x6F2113A1, "call 0x6f1c4fe0")
    pin_insn("q2_core_ally_arg1_ref", 0x6F2113B7, "push dword ptr [ebp - 4]")
    pin_insn("q2_core_ally_arg0_cand", 0x6F2113BD, "push edi")
    pin_insn("q2_core_ally_call", 0x6F2113BE, "call 0x6f1c4fe0")
    pin_insn("q2_core_add_bit", 0x6F2113D9, "call 0x6f209e10")
    pin_insn("q2_core_loop_12", 0x6F2113F4, "cmp edi, 0xc")
    # 0x6f1c4fe0 方向性钉
    pin_insn("q2_4fe0_get_cand", 0x6F1C4FE3, "push dword ptr [ebp + 8]")
    pin_insn("q2_4fe0_passive_off", 0x6F1C4FF2, "lea ecx, [eax + 0x38]")
    pin_insn("q2_4fe0_test_ref", 0x6F1C4FFA, "mov ecx, dword ptr [ebp + 0xc]")

    # 单一调用者核实
    c20_callers = find_rel32_callers(pe, 0x6F210C20)
    cb0_callers = find_rel32_callers(pe, 0x6F210CB0)
    chk("q2_c20_single_caller", c20_callers == [(0x6F1E0D3D, "call")], str(c20_callers))
    chk("q2_cb0_single_caller", cb0_callers == [(0x6F1E0D7D, "call")], str(cb0_callers))
    lines.append("  0x6f210c20/0x6f210cb0: 写 [force+0x3c]=whichPlayer → 调 0x6f211290(filter,-1,mode=1/2) → 清 [force+0x3c]=0")
    lines.append("  0x6f211290: 仅扫槽 0..11 且 [player+0x270]!=0；先压槽 8 调 filter->vt[+0x78] 并弹槽 8，再按 0x6f1c4fe0(cand_slot, ref_slot) 判联盟")

    # ------------------------------------------------------------------
    # §3 Q3 水面两名（SetWaterBaseColor / SetWaterDeforms）
    # ------------------------------------------------------------------
    lines.append("\n## §3 Q3 水面两名（E-0314 增补：SetWaterBaseColor / SetWaterDeforms）")
    pin_insn("q3_color_load_a", 0x6F1F7D63, "mov eax, dword ptr [ebp + 0x14]")
    pin_insn("q3_color_load_r", 0x6F1F7D69, "mov eax, dword ptr [ebp + 8]")
    pin_insn("q3_color_load_g", 0x6F1F7D74, "mov eax, dword ptr [ebp + 0xc]")
    pin_insn("q3_color_load_b", 0x6F1F7D7F, "mov eax, dword ptr [ebp + 0x10]")
    pin_insn("q3_color_tail", 0x6F1F7D91, "jmp 0x6f76f890")
    pin_insn("q3_color_get_terrain", 0x6F76F891, "call 0x6f771060")
    pin_insn("q3_color_setter", 0x6F76F898, "call 0x6f73d9d0")
    pin_insn("q3_color_write_324", 0x6F73D9D8, "mov dword ptr [ecx + 0x324], eax")

    pin_insn("q3_deform_arg", 0x6F1F7DA3, "mov ecx, dword ptr [ebp + 8]")
    pin_insn("q3_deform_tail", 0x6F1F7DA7, "jmp 0x6f76f8a0")
    pin_insn("q3_deform_get_terrain", 0x6F76F8A3, "call 0x6f771060")
    pin_insn("q3_deform_write_73c", 0x6F76F8A8, "mov dword ptr [eax + 0x73c], esi")

    # GetTerrain 单例与 CTerrain::ctor 默认值
    pin_insn("q3_singleton_load", 0x6F771083, "mov eax, dword ptr [0x6fbee158]")
    pin_insn("q3_singleton_size", 0x6F771094, "push 0x22f0")
    pin_insn("q3_singleton_ctor", 0x6F7710AE, "call 0x6f70be00")
    pin_insn("q3_ctor_default_73c", 0x6F70C61A, "mov dword ptr [ebx + 0x73c], 0")
    pin_insn("q3_ctor_default_324_ld", 0x6F70C624, "mov eax, dword ptr [0x6fb6a508]")
    pin_insn("q3_ctor_default_324_st", 0x6F70C629, "mov dword ptr [ebx + 0x324], eax")
    default_color_u32 = pe.r32(0x6FB6A508)
    chk("q3_default_color_ffffffff", default_color_u32 == 0xFFFFFFFF, f"0x{default_color_u32:08x}")

    # 下游消费站（E-0300 增补十二/十三互证）
    pin_insn("q3_read_324_water", 0x6F72F71B, "lea ecx, [edi + 0x324]")
    pin_insn("q3_read_324_shore", 0x6F74267E, "lea edx, [edx + 0x324]")
    pin_insn("q3_read_73c_update", 0x6F72F7CB, "cmp dword ptr [edi + 0x73c], esi")
    pin_insn("q3_read_73c_getdeform", 0x6F72F7D6, "call 0x6f725ca0")
    pin_insn("q3_read_73c_sample", 0x6F72F889, "call 0x6f727660")

    # 双通道写站负结论：通道 A（地形带位移扫）＋通道 B（全 .text GetTerrain 调用者与 setter 调用者扫）
    hits_73c = scan_disp_in_range(pe, 0x6F700000, 0x6F775000, 0x73C)
    hits_324 = [h for h in scan_disp_in_range(pe, 0x6F700000, 0x6F775000, 0x324) if "sub esp" not in h[2]]
    chk("q3_chA_73c_exact4", [a for _, a, _ in hits_73c] == [0x6F70C61A, 0x6F72F7CB, 0x6F76C656, 0x6F76F8A8], str(hits_73c))
    chk("q3_chA_324_exact5", [a for _, a, _ in hits_324] == [0x6F70C381, 0x6F70C629, 0x6F72F71B, 0x6F73D9D8, 0x6F74267E], str(hits_324))

    c_d9d0 = find_rel32_callers(pe, 0x6F73D9D0)
    c_c650 = find_rel32_callers(pe, 0x6F76C650)
    c_f890 = find_rel32_callers(pe, 0x6F76F890)
    c_f8a0 = find_rel32_callers(pe, 0x6F76F8A0)
    c_1060 = find_rel32_callers(pe, 0x6F771060)
    # Check 0x6f76c650 pointer refs in all sections
    pat_c650 = struct.pack("<I", 0x6F76C650)
    ptr_c650 = sum(pe.data[raw : raw + min(vs, rs)].count(pat_c650) for _, _, vs, raw, rs in pe.secs)
    chk("q3_chB_d9d0_only_f898", c_d9d0 == [(0x6F76F898, "call")], str(c_d9d0))
    chk("q3_chB_c650_zero_callers", c_c650 == [] and ptr_c650 == 0, f"callers={c_c650} ptrs={ptr_c650}")
    chk("q3_chB_f890_only_native", c_f890 == [(0x6F1F7D91, "jmp")], str(c_f890))
    chk("q3_chB_f8a0_only_native", c_f8a0 == [(0x6F1F7DA7, "jmp")], str(c_f8a0))
    chk("q3_chB_1060_total162", len(c_1060) == 162, f"n={len(c_1060)}")
    # Check all 162 callers of 0x6f771060 for +0x73c/+0x324 direct access in next 48B
    t_va, t_off, tbuf = pe.sec_slice(".text")
    after_73c, after_324 = [], []
    for call_va, _ in c_1060:
        off_after = (call_va - t_va) + 5
        for ins in pe.md.disasm(tbuf[off_after : off_after + 48], call_va + 5):
            if "0x73c" in ins.op_str:
                after_73c.append((call_va, ins.address))
            if "0x324" in ins.op_str:
                after_324.append((call_va, ins.address))
    chk("q3_chB_after1060_73c_only_f8a8", {a for _, a in after_73c} == {0x6F76F8A8}, str(after_73c))
    chk("q3_chB_after1060_324_none", after_324 == [], str(after_324))
    lines.append(f"  CTerrain 单例 [0x6fbee158] (size=0x22f0, ctor=0x6f70be00)：")
    lines.append(f"    +0x324 水体基色：默认值 [0x6fb6a508]=0x{default_color_u32:08x}；唯一运行期写站 SetWaterBaseColor→0x6f76f890→0x6f73d9d0（A<<24|R<<16|G<<8|B 无钳位 &0xFF）")
    lines.append(f"    +0x73c 水面形变开关：默认值 0；唯一可达运行期写站 SetWaterDeforms→0x6f76f8a0（原样写 dword）；孤立 setter 0x6f76c650 全盘 0 调用/0 指针引用")

    # ------------------------------------------------------------------
    # §4 Q4 地址冲突终裁（StringHash / S2I ＋ ForceEnumAllies / Enemies）
    # ------------------------------------------------------------------
    lines.append("\n## §4 Q4 地址冲突终裁（native_table.rs 全对，e0328.md 叙述四处笔误）")
    # StringHash: 0x6f1f8470 valid vs 0x6f1f8450 mid-instruction of StringCase@0x6f1f83e0
    chk("q4_sh_8470_prev_cc", pe.read_bytes(0x6F1F846F, 1) == b"\xcc")
    chk("q4_sh_8470_prologue", pe.read_bytes(0x6F1F8470, 3) == b"\x55\x8b\xec")
    pin_insn("q4_sh_8470_storm590_call", 0x6F1F8485, "call 0x6f120694")
    chk("q4_sh_thunk_iat590", pe.iat.get(0x6F94E6C0) == "Storm.dll!#590", str(pe.iat.get(0x6F94E6C0)))
    # Verify 0x6f1f8450 is byte +4 of 5-byte `call 0x6f1da520` @ 0x6f1f844c inside StringCase@0x6f1f83e0
    sc_insns = pe.disasm_func(0x6F1F83E0, 200)
    sc_at_4c = [x for x in sc_insns if x[0] == 0x6F1F844C]
    chk("q4_sh_8450_mid_insn", len(sc_at_4c) == 1 and sc_at_4c[0][1] == 5 and sc_at_4c[0][2] == "call", str(sc_at_4c))

    # S2I: 0x6f1f33c0 valid vs 0x6f1f3390 inside ReviveHeroLoc@0x6f1f3380
    chk("q4_s2i_33c0_prev_cc", pe.read_bytes(0x6F1F33BE, 2) == b"\xcc\xcc")
    chk("q4_s2i_33c0_prologue", pe.read_bytes(0x6F1F33C0, 3) == b"\x55\x8b\xec")
    pin_insn("q4_s2i_33c0_jmp_atoi", 0x6F1F33D8, "jmp dword ptr [0x6f94e3e0]")
    chk("q4_s2i_iat_atoi", pe.iat.get(0x6F94E3E0) == "MSVCR120.dll!atoi", str(pe.iat.get(0x6F94E3E0)))
    rhl_insns = pe.disasm_func(0x6F1F3380, 128)
    rhl_at_90 = [x for x in rhl_insns if x[0] == 0x6F1F3390]
    chk("q4_s2i_3390_inside_reviveheroloc", len(rhl_at_90) == 1 and rhl_at_90[0][2] == "test", str(rhl_at_90))

    # Bonus: ForceEnumAllies/Enemies 0x6f1e0d10/0x6f1e0d50 vs e0328 line 99 0x6f1e0f40/0x6f1e0fc0
    chk("q4_fea_0d10_entry", pe.read_bytes(0x6F1E0D0C, 4) == b"\xcc\xcc\xcc\xcc" and pe.read_bytes(0x6F1E0D10, 3) == b"\x55\x8b\xec")
    chk("q4_fee_0d50_entry", pe.read_bytes(0x6F1E0D4C, 4) == b"\xcc\xcc\xcc\xcc" and pe.read_bytes(0x6F1E0D50, 3) == b"\x55\x8b\xec")
    chk("q4_0f40_not_entry", pe.read_bytes(0x6F1E0F3F, 1) != b"\xcc" and pe.read_bytes(0x6F1E0F40, 3) != b"\x55\x8b\xec")
    reg_vas = {v[1] for v in reg.values()}
    chk("q4_0fc0_not_registered", 0x6F1E0FC0 not in reg_vas and pe.insn_at(0x6F1E0FEA) == "ret 0x18")
    lines.append("  StringHash: 真入口=0x6f1f8470（注册站 0x6f1e9c1c，前 0xcc，调 Storm.dll!#590）；e0328 记 0x6f1f8450 落在 StringCase@0x6f1f83e0 指令 0x6f1f844c call 末字节")
    lines.append("  S2I:        真入口=0x6f1f33c0（注册站 0x6f1e9ba4，前 0xcc，跳 MSVCR120.dll!atoi）；e0328 记 0x6f1f3390 落在 ReviveHeroLoc@0x6f1f3380 内部 test ecx,ecx")
    lines.append("  连带 ForceEnumAllies/Enemies: 真入口=0x6f1e0d10/0x6f1e0d50（注册站 0x6f1eb56c/0x6f1eb580）；e0328 行 99 记 0x6f1e0f40(中段)/0x6f1e0fc0(未注册 ret 0x18 助手)")

    # ------------------------------------------------------------------
    # 汇总
    # ------------------------------------------------------------------
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = len(checks) - passed
    lines.append(f"\n## 自检结果: PASS={passed}/{len(checks)} FAIL={failed}")
    for tag, ok, detail in checks:
        if not ok:
            lines.append(f"  [FAIL] {tag}: {detail}")
    text = "\n".join(lines) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"probe_e0328_e0314_remain7_static: PASS={passed}/{len(checks)} FAIL={failed} sha256={digest}")
    for tag, ok, detail in checks:
        if not ok:
            print(f"  FAIL {tag}: {detail}")

    if "--write" in argv:
        if failed:
            print(f"REFUSED --write: 自检失败 {failed} 项，摘要未写入")
            return 2
        with open(SUMMARY_OUT, "wb") as f:
            f.write((text + f"# probe_output_sha256={digest}\n").encode("utf-8"))
        print(f"WROTE {SUMMARY_OUT}")
    if "--check" in argv:
        if not os.path.exists(SUMMARY_OUT):
            print("DOUBLE-RUN: MISSING")
            return 3
        old = open(SUMMARY_OUT, "r", encoding="utf-8").read().split("# probe_output_sha256=")[-1].strip()
        same = (old == digest)
        print(f"DOUBLE-RUN: {'ALL-MATCH' if same else 'MISMATCH'}")
        if not same:
            return 3
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
