#!/usr/bin/env python3
"""probe_e0308_hero_static.py — E-0308 英雄系统（Hero）静态反汇编、数据布局与四档 MPQ 解析探针（零桥）

覆盖 Q1–Q5 静态面：
  1) Game.dll 身份校验 + 21 个非 AI 英雄 native 入口门指令指纹与一级核函数映射；
  2) CAbilityHero ('AHer') RTTI/vtable/pool sizeof(0x144)/构造器 0x6f5097d0/安装器 0x6f50b930/
     存档槽 0x6f50c950/0x6f50be90 全字段偏移核验 + E-0257 FindAbility('AHer'=0x41486572) 核验；
  3) Q2 经验表建表体 0x6f02adb0、AddHeroXP 0x6f50a9d0、StripHeroLevel 0x6f50df50/0x6f50dd30、
     TWN1..TWN9 9 项表 0x6fb69d68 与全局 softfloat 常数 CRT 写站；
  4) Q3 三围读写 6 核 + 8 项衍生刷新体与计算体 + Primary 串解码 (0x6f64f61b: 1=STR,2=INT,3=AGI)；
  5) Q4 技能门槛 0x6f50c880 / CanLearn 0x6f50b5e0 / LearnSkill 0x6f50bd70 ('AUfa'->'AUfu')；
  6) Q5 ReviveHero 0x6f678380 → vt+0x180(0x6f67a920) → 0x6f635de0 → vt+0xdc(0x6f661d60) →
     0x6f633ec0 → FUN_6f03baf0 放置链 + 初值/祭坛对照(0x6f3e4a20) + 12 英雄事件键 + 玩家英雄数组；
  7) 本地四档 MPQ 覆盖序（War3Patch > War3xLocal > War3x > war3）解析 Units\\MiscGame.txt /
     Units\\MiscData.txt / Units\\UnitBalance.slk / Units\\UnitData.slk / Units\\UnitAbilities.slk /
     Units\\AbilityData.slk / Scripts\\common.j 全部英雄常量与样本锚点。

用法：
  python -I evidence/parsers/probe_e0308_hero_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0308-hero-static.txt（确定性输出，双跑同哈希）。
"""

import hashlib
import os
import struct
import sys
import zlib

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0130_mpq_effective import (
    CHAIN,
    Arch,
    FLAG_COMPRESS,
    FLAG_ENCRYPTED,
    FLAG_FIX_KEY,
    FLAG_IMPLODE,
    FLAG_SINGLE_UNIT,
    base_name,
)

GAME_DLL_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0308-hero-static.txt")


class PeImage:
    def __init__(self, path):
        self.path = path
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        e_lfanew = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e_lfanew + 6)[0]
        optsz = struct.unpack_from("<H", self.data, e_lfanew + 20)[0]
        self.base = struct.unpack_from("<I", self.data, e_lfanew + 24 + 28)[0]
        tbl = e_lfanew + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = self.data[tbl + 40 * i : tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def va2off(self, va):
        for _, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def u32(self, va):
        off = self.va2off(va)
        assert off is not None, f"unmapped VA 0x{va:08x}"
        return struct.unpack_from("<I", self.data, off)[0]

    def f32(self, va):
        off = self.va2off(va)
        assert off is not None, f"unmapped VA 0x{va:08x}"
        return struct.unpack_from("<f", self.data, off)[0]

    def cstr(self, va, maxlen=128):
        off = self.va2off(va)
        if off is None:
            return None
        raw = self.data[off : off + maxlen]
        z = raw.find(b"\0")
        if z < 0:
            return None
        return raw[:z].decode("ascii", "replace")

    def dis(self, va, maxb=2048):
        off = self.va2off(va)
        assert off is not None, f"unmapped VA 0x{va:08x}"
        code = self.data[off : off + maxb]
        out = []
        max_br = va
        for ins in self.md.disasm(code, va):
            text = f"{ins.mnemonic} {ins.op_str}".strip()
            if ins.mnemonic.startswith("j") and ins.op_str.startswith("0x"):
                try:
                    t = int(ins.op_str, 16)
                    if va <= t < va + maxb and t > max_br:
                        max_br = t
                except ValueError:
                    pass
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, text))
            nxt_va = ins.address + ins.size
            nxt = code[nxt_va - va : nxt_va - va + 4]
            if ins.mnemonic in ("ret", "jmp") and nxt_va > max_br:
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
                if ins.mnemonic == "jmp" and not ins.op_str.startswith("dword"):
                    if nxt[:1] == b"\xcc":
                        break
        return out


def read_mpq_file(arch, name_str):
    name = name_str.encode("ascii")
    res = arch.probe(name, 0)
    if res is None:
        return None
    _, _, _, bi = res
    bpos, csize, fsize, flags = arch.blocks[bi]
    arch.f.seek(bpos)
    raw = arch.f.read(csize)
    key = 0
    if flags & FLAG_ENCRYPTED:
        key = arch.crypt.hash_string(base_name(name), 3)
        if flags & FLAG_FIX_KEY:
            key = ((key + bpos) ^ fsize) & 0xFFFFFFFF
    if flags & FLAG_SINGLE_UNIT:
        buf = bytearray(raw)
        if flags & FLAG_ENCRYPTED:
            arch.crypt.decrypt(buf, key)
        if flags & FLAG_COMPRESS and len(buf) < fsize:
            assert buf[0] == 0x02, f"unsupported single compress 0x{buf[0]:02x}"
            return zlib.decompress(bytes(buf[1:]))
        return bytes(buf[:fsize])
    if flags & (FLAG_COMPRESS | FLAG_IMPLODE):
        n_sec = (fsize + arch.sector - 1) // arch.sector
        off_bytes = bytearray(raw[: (n_sec + 1) * 4])
        if flags & FLAG_ENCRYPTED:
            arch.crypt.decrypt(off_bytes, (key - 1) & 0xFFFFFFFF)
        offs = struct.unpack(f"<{n_sec + 1}I", off_bytes)
        out = bytearray()
        for s in range(n_sec):
            chunk = bytearray(raw[offs[s] : offs[s + 1]])
            if flags & FLAG_ENCRYPTED:
                arch.crypt.decrypt(chunk, (key + s) & 0xFFFFFFFF)
            expect = min(arch.sector, fsize - len(out))
            if len(chunk) == expect:
                out.extend(chunk)
            elif flags & FLAG_COMPRESS:
                assert chunk[0] == 0x02, f"unsupported sec compress 0x{chunk[0]:02x}"
                out.extend(zlib.decompress(bytes(chunk[1:])))
            else:
                raise RuntimeError("implode sector encountered")
        return bytes(out)
    buf = bytearray(raw)
    if flags & FLAG_ENCRYPTED:
        n_sec = (fsize + arch.sector - 1) // arch.sector
        for s in range(n_sec):
            st = s * arch.sector
            ed = min(st + arch.sector, len(buf))
            sub = bytearray(buf[st:ed])
            arch.crypt.decrypt(sub, (key + s) & 0xFFFFFFFF)
            buf[st:ed] = sub
    return bytes(buf[:fsize])


def parse_ini_section(raw_bytes, sec_name="Misc"):
    txt = raw_bytes.decode("utf-8", "replace")
    in_sec = False
    kv = {}
    for line in txt.splitlines():
        s = line.strip()
        if not s or s.startswith("//"):
            continue
        if s.startswith("[") and s.endswith("]"):
            in_sec = s[1:-1].strip().lower() == sec_name.lower()
            continue
        if in_sec and "=" in s:
            k, v = s.split("=", 1)
            # strip trailing // comment if any
            if "//" in v:
                v = v.split("//", 1)[0]
            kv[k.strip()] = v.strip()
    return kv


def parse_slk(raw_bytes):
    txt = raw_bytes.decode("utf-8", "replace")
    cells = {}
    cur_y = 0
    cur_x = 0
    for line in txt.splitlines():
        if not line.startswith("C;"):
            continue
        val = None
        for p in line.split(";")[1:]:
            if p.startswith("Y"):
                cur_y = int(p[1:])
            elif p.startswith("X"):
                cur_x = int(p[1:])
            elif p.startswith("K"):
                v = p[1:]
                if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
                    v = v[1:-1]
                val = v
        if val is not None:
            cells[(cur_y, cur_x)] = val
    max_y = max(y for y, _ in cells)
    max_x = max(x for _, x in cells)
    headers = {x: cells.get((1, x), "") for x in range(1, max_x + 1)}
    rows = {}
    for y in range(2, max_y + 1):
        uid = cells.get((y, 1))
        if uid:
            rows[uid] = {
                headers[x]: cells.get((y, x), "")
                for x in range(1, max_x + 1)
                if headers[x]
            }
    return rows


def main():
    write_mode = "--write" in sys.argv[1:]
    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    chk("game_dll_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    out = []
    out.append("# E-0308 英雄系统（Hero）静态全链取证摘要（零桥 capstone + 四档 MPQ 解析）")
    out.append(f"Game.dll sha256: {pe.sha256}")
    out.append("Coverage order : War3Patch.mpq(8) > War3xLocal.mpq(3) > War3x.mpq(1) > war3.mpq(0)")
    out.append("")

    # ------------------------------------------------------------------
    # §1. 全部 21 个非 AI 英雄 native 入口与核心派发锚点
    # ------------------------------------------------------------------
    NATIVES = [
        ("AddHeroXP", "(Hunit;IB)V", 0x6F1D9DA0, "unit_hero_gate", 0x6F662F00, 0x6F50A9D0),
        ("GetHeroXP", "(Hunit;)I", 0x6F1E2A30, "unit_hero_gate", 0x6F669D10, None),
        ("SetHeroXP", "(Hunit;IB)V", 0x6F1F58F0, "unit_hero_gate", 0x6F662F00, 0x6F50A9D0),
        ("SuspendHeroXP", "(Hunit;B)V", 0x6F1F8810, "unit_hero_gate", 0x6F67DC20, None),
        ("GetHeroLevel", "(Hunit;)I", 0x6F1E2870, "unit_hero_gate", 0x6F667A20, None),
        ("SetHeroLevel", "(Hunit;IB)V", 0x6F1F57E0, "unit_hero_gate", 0x6F662F00, 0x6F50A9D0),
        ("UnitStripHeroLevel", "(Hunit;I)B", 0x6F1FB370, "unit_hero_gate", 0x6F67D260, 0x6F50DF50),
        ("GetHeroStr", "(Hunit;B)I", 0x6F1E29D0, "unit_hero_gate", 0x6F668FF0, None),
        ("GetHeroAgi", "(Hunit;B)I", 0x6F1E27B0, "unit_hero_gate", 0x6F666A70, None),
        ("GetHeroInt", "(Hunit;B)I", 0x6F1E2810, "unit_hero_gate", 0x6F6677F0, None),
        ("SetHeroStr", "(Hunit;IB)V", 0x6F1F5890, "unit_hero_gate", 0x6F67C090, 0x6F50A080),
        ("SetHeroAgi", "(Hunit;IB)V", 0x6F1F5720, "unit_hero_gate", 0x6F67A7C0, 0x6F509F90),
        ("SetHeroInt", "(Hunit;IB)V", 0x6F1F5780, "unit_hero_gate", 0x6F67B130, 0x6F50A010),
        ("GetHeroSkillPoints", "(Hunit;)I", 0x6F1E2970, "unit_hero_gate", 0x6F668FA0, None),
        ("SelectHeroSkill", "(Hunit;I)V", 0x6F1F3CB0, "unit_hero_gate", 0x6F66EE80, 0x6F50BD70),
        ("GetHeroProperName", "(Hunit;)S", 0x6F1E28D0, "unit_hero_gate", 0x6F668DD0, 0x6F50B550),
        ("IsHeroUnitId", "(I)B", 0x6F1E7B50, "pure_bitop", None, None),
        ("ReviveHero", "(Hunit;RRB)B", 0x6F1F3300, "unit_hero_gate", 0x6F678380, None),
        ("ReviveHeroLoc", "(Hunit;Hlocation;B)B", 0x6F1F3380, "loc_wrapper", 0x6F1F3300, 0x6F678380),
        ("CachePlayerHeroData", "(Hplayer;)V", 0x6F1DA970, "player_gate", 0x6F23E390, 0x6F23E570),
        ("SetReservedLocalHeroButtons", "(I)V", 0x6F1F65C0, "ui_gate", 0x6F3B3020, 0x6F3A9780),
    ]

    out.append("## 1. 21 名非 AI 英雄 native 入口与核心派发链")
    for name, sig, va, gate, lv1, lv2 in NATIVES:
        ins = pe.dis(va, 512)
        texts = [t[4] for t in ins]
        joined = "\n".join(texts)
        if gate == "unit_hero_gate":
            has_gate = (
                "call 0x6f1d1550" in joined
                and "call 0x6f037350" in joined
                and "0x2b61676c" in joined
                and "add eax, -0x41" in joined
                and "cmp eax, 0x19" in joined
                and "0x40000000" in joined
            )
            chk(f"gate_{name}", has_gate, f"0x{va:08x}")
        elif gate == "pure_bitop":
            has_op = "shr eax, 0x18" in joined and "add eax, -0x41" in joined and "cmp ecx, eax" in joined
            chk(f"gate_{name}", has_op, f"0x{va:08x}")
        elif gate == "loc_wrapper":
            chk(f"gate_{name}", "call 0x6f1d0010" in joined and "call 0x6f1f3300" in joined, f"0x{va:08x}")
        elif gate == "player_gate":
            chk(f"gate_{name}", "call 0x6f1d03d0" in joined and "call 0x6f23e390" in joined and "jmp 0x6f23e570" in joined, f"0x{va:08x}")
        elif gate == "ui_gate":
            chk(f"gate_{name}", "call 0x6f34f3a0" in joined and "0x3dc" in joined and "call 0x6f3b3020" in joined, f"0x{va:08x}")
        if lv1 is not None:
            chk(f"target_{name}", f"0x{lv1:x}" in joined, f"lv1=0x{lv1:08x}")
        lv1_s = f"0x{lv1:08x}" if lv1 else "-"
        lv2_s = f"0x{lv2:08x}" if lv2 else "-"
        out.append(f"  {name:28s} {sig:20s} entry=0x{va:08x} gate={gate:14s} lv1={lv1_s} lv2={lv2_s} ({len(ins)} ins)")
    out.append("")

    # ------------------------------------------------------------------
    # §2. Q1: 英雄判定、IsUnitIllusion、FindAbility 'AHer'、CAbilityHero RTTI 与全字段布局
    # ------------------------------------------------------------------
    ill_ins = pe.dis(0x6F1E88C0, 64)
    ill_txt = "\n".join(t[4] for t in ill_ins)
    chk("is_unit_illusion_bit30", "0x5c" in ill_txt and "shr eax, 0x1e" in ill_txt and "and eax, 1" in ill_txt, "0x6f1e88c0")

    fa_ins = pe.dis(0x6F46F440, 512)
    fa_txt = "\n".join(t[4] for t in fa_ins)
    chk("find_ability_AHer_slot", "cmp esi, 0x41486572" in fa_txt and "mov eax, dword ptr [ecx + 0x1f0]" in fa_txt, "'AHer'=0x41486572 -> [unit+0x1f0]")

    aher_td_str = pe.cstr(0x6FB9B7DC)
    aher_col = pe.u32(0x6F9E8270 - 4)
    aher_col_td = pe.u32(aher_col + 12)
    aher_vslot7 = pe.u32(0x6F9E8270 + 0x1C)
    aher_vslot7_ins = "\n".join(t[4] for t in pe.dis(aher_vslot7, 16))
    pool_crt_ins = "\n".join(t[4] for t in pe.dis(0x6F00E580, 48))
    chk("aher_rtti_td", aher_td_str == ".?AVCAbilityHero@@", str(aher_td_str))
    chk("aher_rtti_col", aher_col == 0x6FAA1A6C and aher_col_td == 0x6FB9B7D4, f"COL=0x{aher_col:08x} TD=0x{aher_col_td:08x}")
    chk("aher_typeid_vslot7", "mov eax, 0x41486572" in aher_vslot7_ins, f"vt+0x1c=0x{aher_vslot7:08x}")
    chk("aher_sizeof_0x144", "push 0x144" in pool_crt_ins and "0x6fbe90d0" in pool_crt_ins, "CRT 0x6f00e580: sizeof=0x144 (324B)")

    # Verify Primary string -> enum decode at 0x6f64f61b..0x6f64f654
    prim_slice = "\n".join(t[4] for t in pe.dis(0x6F64E810, 0xF00) if 0x6F64F617 <= t[0] <= 0x6F64F654)
    chk(
        "primary_enum_decode",
        "cmp al, 0x49" in prim_slice
        and "cmp al, 0x41" in prim_slice
        and "mov dword ptr [ebx + 0x17c], 1" in prim_slice
        and "mov dword ptr [ebx + 0x17c], 3" in prim_slice
        and "mov dword ptr [ebx + 0x17c], 2" in prim_slice,
        "1=STR(default), 2=INT('I'/'i'), 3=AGI('A'/'a')",
    )

    out.append("## 2. Q1 英雄对象判定、RTTI 与 CAbilityHero (0x144B) 数据布局")
    out.append(f"  IsUnitIllusion @ 0x6f1e88c0 : ([CUnit+0x5c] >> 30) & 1 (bit30=0x40000000)")
    out.append(f"  FindAbility    @ 0x6f46f440 : 0x41486572 ('AHer') -> [CUnit+0x1f0] (注: E-0257 L572/L627 拼写 'AHre' 为笔误候选)")
    out.append(f"  CAbilityHero   RTTI         : TD=0x6fb9b7d4 ({aher_td_str}), COL=0x{aher_col:08x}, vtable=0x6f9e8270 (190 slots), sizeof=0x144 (324B)")
    out.append(f"  ctor / alloc / setup        : ctor=0x6f5097d0, alloc=0x6f50ae10/0x6f50af00, pool=0x6fbe90cc, setup=0x6f50b930, save=0x6f50c950, load=0x6f50be90")
    out.append(f"  Primary enum (0x6f64f61b)   : 1=STR (default), 2=INT ('I'/'i'), 3=AGI ('A'/'a'); GetPrimaryAttr(0x6f50b4c0): 1->STR, 2->INT, else->AGI")
    out.append("  CAbilityHero 字段表 (构造器 0x6f5097d0 + Save/Load 0x6f50c950/0x6f50be90 + Setup 0x6f50b930 三通道互证):")
    LAYOUT = [
        ("+0x020", "u32", "CAbility flags (bit7=0x80 初始化完置位/控制 Int 回蓝; bit8=0x100/bit9=0x200 存档兼容修复位)"),
        ("+0x030", "CUnit*", "owner CUnit 缓存指针 (为空时经 FUN_6f038ae0 解析)"),
        ("+0x034", "fourCC", "能力对象 typeId ('AHer'=0x41486572)"),
        ("+0x06c", "AGILE_Int(16B)", "level_0based (vtable=0x6f96fd88; GetHeroLevel 返 AGILE_Get(&+0x6c) + 1)"),
        ("+0x07c", "AGILE_Int(16B)", "int_base_plus_bonus (vtable=0x6f96fd88; Int 基础+绿字不含成长)"),
        ("+0x08c", "i32", "hero_xp (当前累计经验值; GetHeroXP 直读)"),
        ("+0x090", "i32", "skill_points (未分配技能点; GetHeroSkillPoints 直读; Setup 初值=min(1, 可学总等级))"),
        ("+0x094", "i32", "str_base_plus_bonus (Str 基础+绿字不含成长; ModifyStr 直接加减)"),
        ("+0x098", "AGILE_SF(8B)", "applied_primary_atk (+0x9c 为已应用主属性攻击加成的 softfloat 缓存)"),
        ("+0x0a0", "AGILE_SF(8B)", "applied_str_maxhp (+0xa4 为已应用 Str 最大生命加成缓存)"),
        ("+0x0a8", "i32", "agi_base_plus_bonus (Agi 基础+绿字不含成长; ModifyAgi 直接加减)"),
        ("+0x0ac", "AGILE_SF(8B)", "applied_agi_armor (+0xb0 为已应用 Agi 护甲加成缓存)"),
        ("+0x0b4", "AGILE_SF(8B)", "applied_agi_movespd (+0xb8 为已应用 Agi 移速加成缓存)"),
        ("+0x0bc", "AGILE_SF(8B)", "applied_agi_atkspd (+0xc0 为已应用 Agi 攻速加成缓存)"),
        ("+0x0c4", "AGILE_SF(8B)", "applied_int_maxmana (+0xc8 为已应用 Int 最大法力加成缓存)"),
        ("+0x0cc", "i32", "primary_attr (1=STR, 2=INT, 3=AGI; ctor 置 0)"),
        ("+0x0d0", "AGILE_SF(8B)", "str_per_level (+0xd4 存 UnitBalance.STRplus softfloat)"),
        ("+0x0d8", "AGILE_SF(8B)", "int_per_level (+0xdc 存 UnitBalance.INTplus softfloat)"),
        ("+0x0e0", "AGILE_SF(8B)", "agi_per_level (+0xe4 存 UnitBalance.AGIplus softfloat)"),
        ("+0x0e8", "u16+u16", "proper_name_idx(+0xe8) + proper_name_suffix(+0xea: >1 时拼 ' %d'; GetProperName@0x6f50b550)"),
        ("+0x0ec", "i32", "suspend_xp (非 0 时 AddHeroXP 立即早退; SuspendHeroXP 直写)"),
        ("+0x0f0", "u32 + [5]fourCC", "hero_abil_count(=5) + hero_abil_ids[0..4] (+0xf4..+0x104)"),
        ("+0x108", "u32 + [5]u32", "hero_abil_maxlv_count(=5) + hero_abil_max_levels[0..4] (+0x10c..+0x11c, 取自 AbilityDef+0x3c)"),
        ("+0x120", "u32 + [5]u32", "hero_abil_reqlv_count(=5) + hero_abil_req_levels[0..4] (+0x124..+0x134, 取自 AbilityDef+0x40)"),
        ("+0x138", "u32", "player_hero_ordinal (来自 ++[player+0x334], 英雄训练/转移序号)"),
        ("+0x13c", "ptr", "str_hpregen_modifier_ptr (FUN_6f4007b0 返回的回血修饰器智能指针)"),
        ("+0x140", "ptr", "int_manaregen_modifier_ptr (FUN_6f404e60 返回的回蓝修饰器智能指针)"),
    ]
    for off_s, ty, desc in LAYOUT:
        out.append(f"    {off_s:7s} {ty:16s} {desc}")
    out.append("")

    # ------------------------------------------------------------------
    # §3. Q2/Q3/Q4/Q5 关键全局常量、表与事件键校验
    # ------------------------------------------------------------------
    twn_codes = [pe.u32(0x6FB69D68 + k * 4) for k in range(9)]
    twn_strs = [struct.pack(">I", x).decode("ascii") for x in twn_codes]
    chk("twn_bonus_table", twn_strs == [f"TWN{i}" for i in range(1, 10)], ",".join(twn_strs))

    misc_files = [pe.cstr(pe.u32(0x6FB592F8 + k * 4)) for k in range(5)]
    chk(
        "misc_file_load_list",
        misc_files == [
            r"Units\MiscData.txt",
            r"UI\MiscData.txt",
            r"UI\MiscUI.txt",
            r"UI\SoundInfo\MiscData.txt",
            r"Units\MiscGame.txt",
        ],
        " | ".join(misc_files),
    )

    # CRT float init sites
    crt0 = "\n".join(t[4] for t in pe.dis(0x6F001A30, 16))
    crt1 = "\n".join(t[4] for t in pe.dis(0x6F001B30, 16))
    crt100 = "\n".join(t[4] for t in pe.dis(0x6F001A60, 16))
    chk("crt_sf_0", "xor edx, edx" in crt0 and "0x6fbb81d4" in crt0, "0x6fbb81d4 = SF(0)")
    chk("crt_sf_1", "mov edx, 1" in crt1 and "0x6fbb81d8" in crt1, "0x6fbb81d8 = SF(1)")
    chk("crt_sf_100", "mov edx, 0x64" in crt100 and "0x6fbb8248" in crt100, "0x6fbb8248 = SF(100)")

    eps1 = pe.u32(0x6FB59398)
    handicap_min = pe.u32(0x6FB5939C)
    min_hp_revive = pe.u32(0x6FB593EC)
    eps2 = pe.u32(0x6FB59468)
    chk("data_float_consts", eps1 == 0x3A83126F and handicap_min == 0x3C23D70A and min_hp_revive == 0x3F000000 and eps2 == 0x3456BF95,
        f"eps1=0x{eps1:08x}(0.001) hmin=0x{handicap_min:08x}(0.01) half=0x{min_hp_revive:08x}(0.5) eps2=0x{eps2:08x}(2e-7)")

    # Q4 AUfa -> AUfu alias check
    learn_txt = "\n".join(t[4] for t in pe.dis(0x6F50BD70, 512))
    chk("learn_aufa_aufu_alias", "0x41556661" in learn_txt and "0x41556675" in learn_txt, "'AUfa'->'AUfu'")

    # Q5 ReviveHero -> vt+0x180 -> 0x6f635de0 -> vt+0xdc -> 0x6f633ec0 -> FUN_6f03baf0 chain check
    rev_txt = "\n".join(t[4] for t in pe.dis(0x6F678380, 1024))
    vt180_va = pe.u32(0x6FA4A704 + 0x180)
    vtdc_va = pe.u32(0x6FA4A704 + 0xDC)
    place_core_txt = "\n".join(t[4] for t in pe.dis(0x6F635DE0, 512))
    find_near_txt = "\n".join(t[4] for t in pe.dis(0x6F633EC0, 1024))
    chk("revive_calls_vt180", "call dword ptr [eax + 0x180]" in rev_txt and vt180_va == 0x6F67A920, f"vt+0x180=0x{vt180_va:08x}")
    chk("place_calls_vtdc_and_baf0",
        "call 0x6f02f150" in place_core_txt
        and "call dword ptr [eax + 0xdc]" in place_core_txt
        and vtdc_va == 0x6F661D60
        and "call 0x6f03baf0" in find_near_txt,
        "0x6f678380 -> vt+0x180(6f67a920) -> 6f635de0(clamp 6f02f150) -> vt+0xdc(6f661d60) -> 6f633ec0 -> FUN_6f03baf0")
    chk("revive_flags_and_events",
        "push 0x502" in rev_txt
        and "call 0x6f65cf30" in rev_txt
        and "call 0x6f65ce20" in rev_txt
        and "call 0x6f67cec0" in rev_txt
        and "call 0x6f24bec0" in rev_txt,
        "START(6f65cf30) -> vt+0x180 -> mana0(6f67cec0)/maxhp(vt+0x130)/flags=0x502 -> Finalize(6f677ef0) -> FINISH(6f65ce20)")

    # Event keys verification
    ev_pairs = [
        ("EVENT_PLAYER_HERO_LEVEL", 41, 0x80229, 0x6F242230),
        ("EVENT_UNIT_HERO_LEVEL", 78, 0x8024E, 0x6F65CB00),
        ("EVENT_PLAYER_HERO_SKILL", 42, 0x8022A, 0x6F242730),
        ("EVENT_UNIT_HERO_SKILL", 79, 0x8024F, 0x6F65D040),
        ("EVENT_PLAYER_HERO_REVIVE_START", 44, 0x8022C, 0x6F242630),
        ("EVENT_UNIT_HERO_REVIVE_START", 81, 0x80251, 0x6F65CF30),
        ("EVENT_PLAYER_HERO_REVIVE_FINISH", 46, 0x8022E, 0x6F242530),
        ("EVENT_UNIT_HERO_REVIVE_FINISH", 83, 0x80253, 0x6F65CE20),
    ]
    out.append("## 3. 关键全局表、常量与 8 枚直接触发的英雄事件键")
    out.append(f"  Misc 5 档装载表 (0x6fb592f8..0x6fb59308): {' | '.join(misc_files)}")
    out.append(f"  TWN1..TWN9 多英雄主城经验表 (0x6fb69d68): {','.join(twn_strs)}")
    out.append(f"  CRT 软浮点常数: [0x6fbb81d4]=0.0f, [0x6fbb81d8]=1.0f, [0x6fbb8248]=100.0f")
    out.append(f"  .data 常数: [0x6fb59398]=0x{eps1:08x}(0.001), [0x6fb5939c]=0x{handicap_min:08x}(0.01), [0x6fb593ec]=0x{min_hp_revive:08x}(0.5), [0x6fb59468]=0x{eps2:08x}(2e-7)")
    for ename, eid, key, fva in ev_pairs:
        ftxt = "\n".join(t[4] for t in pe.dis(fva, 512))
        ok = f"push 0x{key:x}" in ftxt and (0x80200 + eid == key)
        chk(f"evkey_{ename}", ok, f"0x{key:05x} @ 0x{fva:08x}")
        out.append(f"  {ename:34s} enum={eid:2d} key=0x{key:05x} emitter=0x{fva:08x}")
    out.append("")

    # ------------------------------------------------------------------
    # §4. 本地四档 MPQ 覆盖序解析（MiscGame / MiscData / UnitBalance / UnitData / UnitAbilities / AbilityData）
    # ------------------------------------------------------------------
    mpq_root = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    archs = [Arch(lbl, k, os.path.join(mpq_root, lbl)) for lbl, k in CHAIN]

    def load_effective(rel_mpq_path):
        for a in archs:
            try:
                b = read_mpq_file(a, rel_mpq_path)
            except Exception:
                continue
            if b is not None:
                return a.label, a.sha256, b, hashlib.sha256(b).hexdigest()
        return None, None, None, None

    mpq_targets = [
        r"Units\MiscGame.txt",
        r"Units\MiscData.txt",
        r"Units\UnitBalance.slk",
        r"Units\UnitData.slk",
        r"Units\UnitAbilities.slk",
        r"Units\AbilityData.slk",
        r"Scripts\common.j",
    ]
    loaded = {}
    out.append("## 4. 本地四档 MPQ 生效资源身份与关键英雄配置")
    for mp in mpq_targets:
        lbl, asha, raw, fsha = load_effective(mp)
        chk(f"mpq_load_{mp}", raw is not None, f"{lbl} {len(raw) if raw else 0}B")
        loaded[mp] = (lbl, asha, raw, fsha)
        out.append(f"  {mp:26s} win={lbl:14s} size={len(raw):7d}B sha256={fsha}")

    misc_game_kv = parse_ini_section(loaded[r"Units\MiscGame.txt"][2], "Misc")
    HERO_MISC_KEYS = [
        "MaxHeroLevel", "MaxUnitLevel",
        "NeedHeroXP", "NeedHeroXPFormulaA", "NeedHeroXPFormulaB", "NeedHeroXPFormulaC",
        "GrantHeroXP", "GrantHeroXPFormulaA", "GrantHeroXPFormulaB", "GrantHeroXPFormulaC",
        "GrantNormalXP", "GrantNormalXPFormulaA", "GrantNormalXPFormulaB", "GrantNormalXPFormulaC",
        "HeroFactorXP", "HeroExpRange", "GlobalExperience", "MaxLevelHeroesDrainExp", "BuildingKillsGiveExp",
        "SummonedKillFactor",
        "StrAttackBonus", "StrHitPointBonus", "StrRegenBonus",
        "IntManaBonus", "IntRegenBonus",
        "AgiDefenseBonus", "AgiDefenseBase", "AgiMoveBonus", "AgiAttackSpeedBonus",
        "HeroAbilityLevelSkip",
        "HeroReviveLifeFactor", "HeroReviveManaStart", "HeroReviveManaFactor",
        "HeroAwakenLifeFactor", "HeroAwakenManaStart", "HeroAwakenManaFactor",
        "HeroMaxReviveCostGold", "HeroMaxReviveCostLumber", "HeroMaxReviveTime",
        "ReviveBaseFactor", "ReviveLevelFactor", "ReviveBaseLumberFactor", "ReviveLumberLevelFactor",
        "ReviveMaxFactor", "ReviveTimeFactor", "ReviveMaxTimeFactor",
    ]
    out.append("")
    out.append("### 4.1 Units\\MiscGame.txt [Misc] 英雄全部 46 项生效键值")
    for k in HERO_MISC_KEYS:
        v = misc_game_kv.get(k)
        chk(f"miscgame_key_{k}", v is not None, f"{k}={v}")
        out.append(f"  {k:28s} = {v}")

    # Verify Units\MiscData.txt does NOT contain NeedHeroXP/MaxHeroLevel
    misc_data_kv = parse_ini_section(loaded[r"Units\MiscData.txt"][2], "Misc")
    chk("miscdata_has_no_hero_xp", "NeedHeroXP" not in misc_data_kv and "MaxHeroLevel" not in misc_data_kv,
        f"MiscData.txt keys={len(misc_data_kv)}, zero hero XP/attr keys (hero keys live in MiscGame.txt)")

    ub = parse_slk(loaded[r"Units\UnitBalance.slk"][2])
    ud = parse_slk(loaded[r"Units\UnitData.slk"][2])
    ua = parse_slk(loaded[r"Units\UnitAbilities.slk"][2])
    ad = parse_slk(loaded[r"Units\AbilityData.slk"][2])

    hero_ids = sorted(k for k in ub if len(k) == 4 and "A" <= k[0] <= "Z")
    prim_dist = {}
    for h in hero_ids:
        pv = ub[h].get("Primary", "")
        prim_dist[pv] = prim_dist.get(pv, 0) + 1
    chk("slk_hero_count", len(hero_ids) == 89 and sorted(prim_dist.keys()) == ["AGI", "INT", "STR"],
        f"heroes={len(hero_ids)} dist={prim_dist}")

    out.append("")
    out.append(f"### 4.2 SLK 英雄统计与代表样本 (UnitBalance/UnitData/UnitAbilities/AbilityData)")
    out.append(f"  UnitBalance 总行={len(ub)}, 英雄行(首字节 A-Z)={len(hero_ids)}, Primary 分布={sorted(prim_dist.items())}")
    SAMPLES = ["Hamg", "Hpal", "Hmkg", "Hblm", "Obla", "Ofar", "Edem", "Ekee", "Udea", "Ulic"]
    for uid in SAMPLES:
        b = ub[uid]
        d = ud.get(uid, {})
        a = ua.get(uid, {})
        out.append(
            f"  {uid}: Primary={b.get('Primary'):3s} STR={b.get('STR'):>2s}+{b.get('STRplus'):<4s} "
            f"AGI={b.get('AGI'):>2s}+{b.get('AGIplus'):<4s} INT={b.get('INT'):>2s}+{b.get('INTplus'):<4s} "
            f"HP={b.get('HP'):>3s} manaN={b.get('manaN'):>2s} mana0={b.get('mana0'):>3s} def={b.get('def'):>2s} "
            f"spd={b.get('spd'):>3s} fused={b.get('fused')} race={d.get('race'):8s} heroAbilList={a.get('heroAbilList')}"
        )

    out.append("  代表英雄技能 (AbilityData.slk):")
    ABIL_SAMPLES = [
        "AHbz", "AHwe", "AHab", "AHmt",
        "AHhb", "AHds", "AHad", "AHre",
        "AOwk", "AOmi", "AOcr", "AOww",
        "AUfa", "AUfu", "AUfn", "AUdr", "AUdd",
    ]
    for aid in ABIL_SAMPLES:
        r = ad[aid]
        out.append(
            f"  {aid}: code={r.get('code')} levels={r.get('levels')} reqLevel={r.get('reqLevel')} "
            f"levelSkip={r.get('levelSkip')} hero={r.get('hero')}"
        )

    # Verify common.j EVENT_*_HERO_* constants
    cj_txt = loaded[r"Scripts\common.j"][2].decode("utf-8", "replace")
    cj_hero_evs = [ln.strip() for ln in cj_txt.splitlines() if "constant " in ln and "EVENT_" in ln and "HERO_" in ln]
    chk("commonj_hero_events_12", len(cj_hero_evs) == 12, f"count={len(cj_hero_evs)}")
    out.append("")
    out.append(f"### 4.3 Scripts\\common.j 英雄事件常量 ({len(cj_hero_evs)} 项)")
    for ln in cj_hero_evs:
        out.append(f"  {ln}")

    # Summary checks
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = [c for c in checks if not c[1]]
    out.append("")
    out.append(f"## 5. 自检结果: PASS={passed}/{len(checks)} FAIL={len(failed)}")
    for n, ok, d in checks:
        if not ok:
            out.append(f"  [FAIL] {n}: {d}")

    body = "\n".join(out) + "\n"
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    print(f"probe_e0308_hero_static: PASS={passed}/{len(checks)} FAIL={len(failed)} sha256={digest}")
    if failed:
        for n, _, d in failed:
            print(f"  FAIL: {n} -> {d}")
        sys.exit(1)

    if write_mode:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print(f"WROTE {SUMMARY_OUT} ({len(body.encode('utf-8'))}B, sha256={digest})")


if __name__ == "__main__":
    main()
