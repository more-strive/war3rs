#!/usr/bin/env python3
"""probe_e0313_fx_env_static.py — E-0313 昼夜/天空・天气/闪电/特效・图像/贴花/漂浮文字 静态取证探针（零桥）

覆盖静态面（全部为盘面 Game.dll 的 capstone 线性反汇编钉值、数据段直读与四档 MPQ 覆盖序实测；
零 REA job、不启动 War3.exe、不碰 crates/）：
  0) 身份核对：Game.dll / War3.exe sha256，生效 MPQ 资源（common.j、Misc 五档表、三份 SLK）sha256 与行列头；
     机械证实 DayLength/Dawn/Dusk/DayHours/EffectDeathTime 全部落于 Units\\MiscData.txt（非 Units\\MiscGame.txt）；
  1) 71+2 条 native 入口静态指纹（与 common.j 及 crates/war3/src/jass/native_table.rs 三方对齐，并抽首条直调/虚调槽）；
  2) RTTI TypeDescriptor → CompleteObjectLocator → vftable 指针钉定（15 类）；
  3) 关键常量、字符串与跳表（Misc 五档表 0x6fb592f8、CGameState 19 键跳表 0x6f26b5f0/d4、effecttype 跳表 0x6f1e1584、
     近似倒数 LUT 0x6f952fc0、255.0f、TextTag 上限 100、Image 默认色 0xffffffff）；
  4) 三份 SLK 读器注册列序静态抽取（FUN_6f766cb0 LightningData 13 列、FUN_6f744520 Weather 44 列、
     FUN_6f763420 UberSplatData 22 列），并与盘面 MPQ 生效 SLK 首行列头机械比对差集。

用法：
  python -I evidence/parsers/probe_e0313_fx_env_static.py [--write]
"""

import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0130_mpq_effective import CHAIN, Arch  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage, read_mpq_file  # noqa: E402

EXPECTED_WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
WAR3_EXE_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
MPQ_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
NATIVE_TABLE_PATH = os.path.join(ROOT, "crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313-fx-env-static.txt")
BS = chr(92)
NL = chr(10)

# 本窗 71 条主目标 native + 2 条交叉引用（Get/SetFloatGameState，供 TIME_OF_DAY=2 入口核对）
NATIVES = [
    # Q1: 昼夜与天空 (5) + FloatGameState 交叉引用 (2)
    ("Q1", "GetTimeOfDayScale", "()R", 0x6F1E5A50),
    ("Q1", "SetTimeOfDayScale", "(R)V", 0x6F1F7060),
    ("Q1", "SuspendTimeOfDay", "(B)V", 0x6F1F8870),
    ("Q1", "SetDayNightModels", "(SS)V", 0x6F1F4940),
    ("Q1", "SetSkyModel", "(S)V", 0x6F1F6650),
    ("Q1-ref", "GetFloatGameState", "(Hfgamestate;)R", 0x6F1E2500),
    ("Q1-ref", "SetFloatGameState", "(Hfgamestate;R)V", 0x6F1F4DA0),
    # Q2-fx: 特效与技能特效 (13) + Handle 存取 (2)
    ("Q2-fx", "AddSpecialEffect", "(SRR)Heffect;", 0x6F1DA240),
    ("Q2-fx", "AddSpecialEffectLoc", "(SHlocation;)Heffect;", 0x6F1DA260),
    ("Q2-fx", "AddSpecialEffectTarget", "(SHwidget;S)Heffect;", 0x6F1DA2A0),
    ("Q2-fx", "AddSpellEffect", "(SHeffecttype;RR)Heffect;", 0x6F1DA2D0),
    ("Q2-fx", "AddSpellEffectById", "(IHeffecttype;RR)Heffect;", 0x6F1DA2F0),
    ("Q2-fx", "AddSpellEffectByIdLoc", "(IHeffecttype;Hlocation;)Heffect;", 0x6F1DA320),
    ("Q2-fx", "AddSpellEffectLoc", "(SHeffecttype;Hlocation;)Heffect;", 0x6F1DA360),
    ("Q2-fx", "AddSpellEffectTarget", "(SHeffecttype;Hwidget;S)Heffect;", 0x6F1DA3C0),
    ("Q2-fx", "AddSpellEffectTargetById", "(IHeffecttype;Hwidget;S)Heffect;", 0x6F1DA3E0),
    ("Q2-fx", "DestroyEffect", "(Heffect;)V", 0x6F1DF5B0),
    ("Q2-fx", "ConvertEffectType", "(I)Heffecttype;", 0x6F1DB740),
    ("Q2-fx", "GetAbilityEffect", "(SHeffecttype;I)S", 0x6F1E15A0),
    ("Q2-fx", "GetAbilityEffectById", "(IHeffecttype;I)S", 0x6F1E15D0),
    ("Q2-ht", "SaveEffectHandle", "(Hhashtable;IIHeffect;)B", 0x6F1F3650),
    ("Q2-ht", "LoadEffectHandle", "(Hhashtable;II)Heffect;", 0x6F1F05B0),
    # Q2-lt: 闪电 (10) + Handle 存取 (2)
    ("Q2-lt", "AddLightning", "(SBRRRR)Hlightning;", 0x6F1DA010),
    ("Q2-lt", "AddLightningEx", "(SBRRRRRR)Hlightning;", 0x6F1DA090),
    ("Q2-lt", "DestroyLightning", "(Hlightning;)B", 0x6F1DF6D0),
    ("Q2-lt", "MoveLightning", "(Hlightning;BRRRR)B", 0x6F1F0D60),
    ("Q2-lt", "MoveLightningEx", "(Hlightning;BRRRRRR)B", 0x6F1F0DE0),
    ("Q2-lt", "GetLightningColorA", "(Hlightning;)R", 0x6F1E2FB0),
    ("Q2-lt", "GetLightningColorR", "(Hlightning;)R", 0x6F1E30A0),
    ("Q2-lt", "GetLightningColorG", "(Hlightning;)R", 0x6F1E3050),
    ("Q2-lt", "GetLightningColorB", "(Hlightning;)R", 0x6F1E3000),
    ("Q2-lt", "SetLightningColor", "(Hlightning;RRRR)B", 0x6F1F5E00),
    ("Q2-ht", "SaveLightningHandle", "(Hhashtable;IIHlightning;)B", 0x6F1F3930),
    ("Q2-ht", "LoadLightningHandle", "(Hhashtable;II)Hlightning;", 0x6F1F07B0),
    # Q3: 天气 (3)
    ("Q3", "AddWeatherEffect", "(Hrect;I)Hweathereffect;", 0x6F1DA650),
    ("Q3", "EnableWeatherEffect", "(Hweathereffect;B)V", 0x6F1E0090),
    ("Q3", "RemoveWeatherEffect", "(Hweathereffect;)V", 0x6F1F3000),
    # Q4-img: 图像 (10) + Handle 存取 (2)
    ("Q4-img", "CreateImage", "(SRRRRRRRRRI)Himage;", 0x6F1DE160),
    ("Q4-img", "DestroyImage", "(Himage;)V", 0x6F1DF660),
    ("Q4-img", "ShowImage", "(Himage;B)V", 0x6F1F7E00),
    ("Q4-img", "SetImageConstantHeight", "(Himage;BR)V", 0x6F1F59F0),
    ("Q4-img", "SetImagePosition", "(Himage;RRR)V", 0x6F1F5A20),
    ("Q4-img", "SetImageColor", "(Himage;IIII)V", 0x6F1F59B0),
    ("Q4-img", "SetImageRender", "(Himage;B)V", 0x6F1F5A60),
    ("Q4-img", "SetImageRenderAlways", "(Himage;B)V", 0x6F1F5A80),
    ("Q4-img", "SetImageAboveWater", "(Himage;BB)V", 0x6F1F5990),
    ("Q4-img", "SetImageType", "(Himage;I)V", 0x6F1F5AA0),
    ("Q4-ht", "SaveImageHandle", "(Hhashtable;IIHimage;)B", 0x6F1F3870),
    ("Q4-ht", "LoadImageHandle", "(Hhashtable;II)Himage;", 0x6F1F06F0),
    # Q4-ubr: 地面贴花 (7) + Handle 存取 (2)
    ("Q4-ubr", "CreateUbersplat", "(RRSIIIIBB)Hubersplat;", 0x6F1DEE80),
    ("Q4-ubr", "DestroyUbersplat", "(Hubersplat;)V", 0x6F1DF7F0),
    ("Q4-ubr", "ResetUbersplat", "(Hubersplat;)V", 0x6F1F3160),
    ("Q4-ubr", "FinishUbersplat", "(Hubersplat;)V", 0x6F1E0830),
    ("Q4-ubr", "ShowUbersplat", "(Hubersplat;B)V", 0x6F1F7E50),
    ("Q4-ubr", "SetUbersplatRender", "(Hubersplat;B)V", 0x6F1F7100),
    ("Q4-ubr", "SetUbersplatRenderAlways", "(Hubersplat;B)V", 0x6F1F7120),
    ("Q4-ht", "SaveUbersplatHandle", "(Hhashtable;IIHubersplat;)B", 0x6F1F3C30),
    ("Q4-ht", "LoadUbersplatHandle", "(Hhashtable;II)Hubersplat;", 0x6F1F0B90),
    # Q4-tt: 漂浮文字 (13) + Handle 存取 (2)
    ("Q4-tt", "CreateTextTag", "()Htexttag;", 0x6F1DEA90),
    ("Q4-tt", "DestroyTextTag", "(Htexttag;)V", 0x6F1DF760),
    ("Q4-tt", "SetTextTagText", "(Htexttag;SR)V", 0x6F1F6F70),
    ("Q4-tt", "SetTextTagPos", "(Htexttag;RRR)V", 0x6F1F6E30),
    ("Q4-tt", "SetTextTagPosUnit", "(Htexttag;Hunit;R)V", 0x6F1F6ED0),
    ("Q4-tt", "SetTextTagColor", "(Htexttag;IIII)V", 0x6F1F6D30),
    ("Q4-tt", "SetTextTagVelocity", "(Htexttag;RR)V", 0x6F1F6FC0),
    ("Q4-tt", "SetTextTagVisibility", "(Htexttag;B)V", 0x6F1F7020),
    ("Q4-tt", "SetTextTagSuspended", "(Htexttag;B)V", 0x6F1F6F40),
    ("Q4-tt", "SetTextTagPermanent", "(Htexttag;B)V", 0x6F1F6E00),
    ("Q4-tt", "SetTextTagAge", "(Htexttag;R)V", 0x6F1F6CF0),
    ("Q4-tt", "SetTextTagLifespan", "(Htexttag;R)V", 0x6F1F6DC0),
    ("Q4-tt", "SetTextTagFadepoint", "(Htexttag;R)V", 0x6F1F6D80),
    ("Q4-ht", "SaveTextTagHandle", "(Hhashtable;IIHtexttag;)B", 0x6F1F3B30),
    ("Q4-ht", "LoadTextTagHandle", "(Hhashtable;II)Htexttag;", 0x6F1F0A90),
]


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def load_native_table():
    with open(NATIVE_TABLE_PATH, encoding="utf-8") as f:
        s = f.read()
    out = {}
    for m in re.finditer(r'"([A-Za-z0-9_]+)",\s*"([^"]+)",\s*(0x[0-9a-fA-F_]+)', s):
        out[m.group(1)] = (m.group(2), int(m.group(3).replace("_", ""), 16))
    return out


def parse_slk(data):
    txt = data.decode("utf-8", "replace")
    cells = {}
    cur_y = 0
    max_x = max_y = 0
    for line in txt.splitlines():
        if not line.startswith("C;"):
            continue
        x = y = None
        val = None
        for part in line.split(";")[1:]:
            if part.startswith("X"):
                x = int(part[1:])
            elif part.startswith("Y"):
                y = int(part[1:])
                cur_y = y
            elif part.startswith("K"):
                v = part[1:]
                if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
                    v = v[1:-1]
                val = v
        if x is not None and val is not None:
            ry = y if y is not None else cur_y
            cells[(ry, x)] = val
            if x > max_x:
                max_x = x
            if ry > max_y:
                max_y = ry
    hdr = [cells.get((1, c), "") for c in range(1, max_x + 1)]
    rows = [cells.get((r, 1), "") for r in range(2, max_y + 1) if (r, 1) in cells]
    return max_x, max_y, hdr, rows


def find_cstr_vas(pe, txt):
    b = txt.encode("ascii") + b"\x00"
    out = []
    pos = 0
    while True:
        i = pe.data.find(b, pos)
        if i < 0:
            break
        for _, sva, _, raw, rsz in pe.secs:
            if raw <= i < raw + rsz:
                out.append(sva + (i - raw))
                break
        pos = i + 1
    return out


def dis_func_summary(pe, va, maxb=0x300):
    """线性反汇编至首处无待达跳标的 ret/尾 jmp，返回 (指令数, 字节长, 直调列表, 虚调槽列表)。"""
    off = pe.va2off(va)
    code = pe.data[off : off + maxb]
    calls = []
    vcalls = []
    max_br = va
    n = 0
    end_va = va
    for ins in pe.md.disasm(code, va):
        n += 1
        end_va = ins.address + ins.size
        mn, op = ins.mnemonic, ins.op_str
        if mn == "call":
            if op.startswith("0x"):
                calls.append(int(op, 16))
            elif "+ 0x" in op:
                m = re.search(r"\+\s*(0x[0-9a-fA-F]+)\]", op)
                if m:
                    vcalls.append("vt+" + m.group(1))
            elif op.startswith("dword ptr ["):
                vcalls.append(op)
        elif mn == "jmp":
            if op.startswith("0x"):
                t = int(op, 16)
                if va <= t < va + maxb:
                    if t > max_br:
                        max_br = t
                else:
                    calls.append(t)  # 尾跳
                    if ins.address >= max_br:
                        break
            elif "+ 0x" in op:
                m = re.search(r"\+\s*(0x[0-9a-fA-F]+)\]", op)
                if m:
                    vcalls.append("tail-vt+" + m.group(1))
                if ins.address >= max_br:
                    break
            else:
                if ins.address >= max_br:
                    break
        elif mn.startswith("j") and op.startswith("0x"):
            t = int(op, 16)
            if va <= t < va + maxb and t > max_br:
                max_br = t
        elif mn in ("ret", "retn") and ins.address >= max_br:
            break
    return n, end_va - va, calls, vcalls


def extract_mov_edx_cstrs(pe, va, maxb=0x300):
    """按指令序提取 fastcall `mov edx, 0x6f...` 压入的列名字面量（LightningData / UberSplatData）。"""
    off = pe.va2off(va)
    code = pe.data[off : off + maxb]
    out = []
    for ins in pe.md.disasm(code, va):
        if ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x6f"):
            v = int(ins.op_str.split(",")[1].strip(), 16)
            s = pe.cstr(v, 96)
            if s and all(0x20 <= ord(c) < 0x7F for c in s):
                out.append(s)
        elif ins.mnemonic in ("ret", "retn"):
            break
    return out


def extract_ptr_table_cstrs(pe, start_va, end_va):
    """按 .rdata 指针数组提取列名表（Weather 0x6fa59728..0x6fa597d8）。"""
    out = []
    for va in range(start_va, end_va, 4):
        s = pe.cstr(pe.u32(va), 96)
        assert s is not None, f"non-cstr ptr at 0x{va:08x}"
        out.append(s)
    return out


def main():
    write = "--write" in sys.argv[1:]
    lines = []
    checks = []

    def chk(name, ok, detail=""):
        checks.append((name, bool(ok), detail))

    game_path = os.path.join(ROOT, GAME_DLL_REL)
    war3_path = os.path.join(ROOT, WAR3_EXE_REL)
    pe = PeImage(game_path)
    with open(war3_path, "rb") as f:
        war3_sha = sha256_bytes(f.read())

    lines.append("# E-0313 静态取证摘要（昼夜与天空／天气·闪电·特效／图像·贴花·漂浮文字）")
    lines.append("")
    lines.append("## 0 身份与四档 MPQ 生效资源（War3Patch(8) > War3xLocal(3) > War3x(1) > war3(0)）")
    lines.append(f"  Game.dll sha256 = {pe.sha256}")
    lines.append(f"  War3.exe sha256 = {war3_sha}")
    chk("id_game_dll", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)
    chk("id_war3_exe", war3_sha == EXPECTED_WAR3_SHA256, war3_sha)

    archs = [(name, Arch(name, prio, os.path.join(MPQ_DIR, name))) for name, prio in CHAIN]

    def eff_read(rel):
        for name, a in archs:
            data = read_mpq_file(a, rel)
            if data is not None:
                return name, data
        return None, None

    res_paths = [
        "Scripts" + BS + "common.j",
        "Units" + BS + "MiscData.txt",
        "UI" + BS + "MiscData.txt",
        "UI" + BS + "MiscUI.txt",
        "UI" + BS + "SoundInfo" + BS + "MiscData.txt",
        "Units" + BS + "MiscGame.txt",
        "Splats" + BS + "LightningData.slk",
        "TerrainArt" + BS + "Weather.slk",
        "Splats" + BS + "UberSplatData.slk",
    ]
    res_map = {}
    for rel in res_paths:
        src, data = eff_read(rel)
        res_map[rel] = (src, data)
        sha = sha256_bytes(data) if data is not None else "MISSING"
        sz = len(data) if data is not None else 0
        lines.append(f"  {rel:34s} src={src:14s} size={sz:6d} sha256={sha}")
    chk("mpq_all_9_present", all(v[1] is not None for v in res_map.values()), f"{len(res_map)}")

    # 校验 Misc 五档表 0x6fb592f8..0x6fb59308 与 MiscData/MiscGame 键落位
    misc_tbl = [pe.cstr(pe.u32(0x6FB592F8 + i * 4)) for i in range(5)]
    lines.append(f"  Misc 装载表 0x6fb592f8[5] = {misc_tbl}")
    chk("misc_loader_table", misc_tbl == res_paths[1:6], str(misc_tbl))

    misc_data_txt = res_map["Units" + BS + "MiscData.txt"][1].decode("utf-8", "replace")
    misc_game_txt = res_map["Units" + BS + "MiscGame.txt"][1].decode("utf-8", "replace")
    misc_kv = {}
    for k in ("DayLength", "Dawn", "Dusk", "DayHours", "EffectDeathTime"):
        m1 = re.findall(r"(?im)^" + k + r"\s*=\s*([^\r\n;]+)", misc_data_txt)
        m2 = re.findall(r"(?im)^" + k + r"\s*=\s*([^\r\n;]+)", misc_game_txt)
        misc_kv[k] = (m1, m2)
        lines.append(f"  Misc 键 {k:16s} Units\\MiscData.txt={m1}  Units\\MiscGame.txt={m2}")
    chk("misc_keys_in_miscdata_not_miscgame",
        all(misc_kv[k][0] == [v] and misc_kv[k][1] == [] for k, v in
            [("DayLength", "480"), ("Dawn", "6"), ("Dusk", "18"), ("DayHours", "24"), ("EffectDeathTime", "5")]),
        str(misc_kv))

    # 1) 71+2 条 native 入口静态指纹 + 三方对齐（NATIVES / native_table.rs / common.j）
    lines.append("")
    lines.append("## 1 71+2 条 native 入口静态指纹与三方对齐（native_table.rs / common.j / Game.dll）")
    nt = load_native_table()
    common_j_txt = res_map["Scripts" + BS + "common.j"][1].decode("utf-8", "replace")
    cj_names = set(re.findall(r"(?m)^(?:constant\s+)?native\s+([A-Za-z0-9_]+)\s+takes\b", common_j_txt))

    nt_mismatches = []
    cj_missing = []
    for grp, name, sig, va in NATIVES:
        got = nt.get(name)
        if got != (sig, va):
            nt_mismatches.append((name, got, (sig, va)))
        if name not in cj_names:
            cj_missing.append(name)
        nins, nbytes, calls, vcalls = dis_func_summary(pe, va)
        c_s = ",".join(f"0x{c:08x}" for c in calls[:8]) + ("..." if len(calls) > 8 else "")
        v_s = (" vt=[" + ",".join(vcalls[:4]) + "]") if vcalls else ""
        lines.append(f"  [{grp:6s}] {name:28s} 0x{va:08x} {sig:38s} {nins:3d}ins/{nbytes:3d}B calls=[{c_s}]{v_s}")

    chk("native_count_71_plus_2", len(NATIVES) == 73, str(len(NATIVES)))
    chk("native_table_exact_match", len(nt_mismatches) == 0, str(nt_mismatches))
    chk("common_j_all_declared", len(cj_missing) == 0, str(cj_missing))

    # 2) RTTI TypeDescriptor -> COL -> vftable 钉定
    lines.append("")
    lines.append("## 2 RTTI 与虚表地址钉定（.rdata 扫描）")
    rdata = [s for s in pe.secs if s[0] == ".rdata"][0]
    r_va, _, r_raw, r_rsz = rdata[1], rdata[2], rdata[3], rdata[4]
    rdata_bytes = pe.data[r_raw : r_raw + r_rsz]
    rtti_expect = [
        (".?AVCGameState@@", 0x6F974908),
        (".?AVCEffectImage@@", 0x6F996C58),
        (".?AVCEffectImagePos@@", 0x6F99E904),
        (".?AVCEffectImageFogged@@", 0x6FA50B40),
        (".?AUCLightningInfo@@", 0x6FA5A6EC),
        (".?AVCWeatherDB@@", 0x6FA59954),
        (".?AVCWeatherEmitter@@", 0x6FA59938),
        (".?AVCUberSplatDB@@", 0x6FA52E88),
        (".?AUCUberSplatInfo@@", 0x6FA5A924),
        (".?AVCTextTagManager@@", 0x6FA67A50),
        (".?AVCSplatEmitter@@", 0x6FA67AE8),
        (".?AVCTextTag@@", None),
        (".?AVCSplat@@", None),
        (".?AVCSplatBucket@@", None),
        (".?AVCSplatKey@@", None),
    ]
    rtti_bad = []
    for rn, want_vt in rtti_expect:
        vas = find_cstr_vas(pe, rn)
        vts = []
        for nva in vas:
            td_va = nva - 8
            pat = struct.pack("<I", td_va)
            p = 0
            while True:
                idx = rdata_bytes.find(pat, p)
                if idx < 0:
                    break
                if idx >= 12 and struct.unpack_from("<I", rdata_bytes, idx - 12)[0] == 0:
                    col_va = r_va + idx - 12
                    cpat = struct.pack("<I", col_va)
                    q = 0
                    while True:
                        j = rdata_bytes.find(cpat, q)
                        if j < 0:
                            break
                        vts.append(r_va + j + 4)
                        q = j + 4
                p = idx + 4
        lines.append(f"  {rn:28s} td={[hex(x-8) for x in vas]} vftable={[hex(x) for x in vts]}")
        if want_vt is None:
            if not vas or vts:
                rtti_bad.append((rn, vas, vts))
        else:
            if want_vt not in vts:
                rtti_bad.append((rn, want_vt, vts))
    chk("rtti_vtables_15", len(rtti_bad) == 0, str(rtti_bad))

    # 3) 关键常量、字符串与跳表
    lines.append("")
    lines.append("## 3 关键常量、字符串与跳表")
    jt_gs_idx = list(pe.data[pe.va2off(0x6F26B5F0) : pe.va2off(0x6F26B5F0) + 16])
    jt_gs_tgt = list(struct.unpack_from("<7I", pe.data, pe.va2off(0x6F26B5D4)))
    jt_eff_tgt = list(struct.unpack_from("<6I", pe.data, pe.va2off(0x6F1E1584)))
    recip_sha = sha256_bytes(pe.data[pe.va2off(0x6F952FC0) : pe.va2off(0x6F952FC0) + 1024])
    c_255 = pe.f32(0x6F956AB0)
    c_tt_cap_data = pe.u32(0x6FB78224)
    c_tt_cap_rdata = pe.u32(0x6FA67A48)
    c_img_col = pe.u32(0x6FB6A508)
    c_zero_bss = pe.va2off(0x6FBB81D4) is None

    lines.append(f"  CGameState 跳表 0x6f26b5f0[16] = {jt_gs_idx}")
    lines.append(f"  CGameState 目标 0x6f26b5d4[7]  = {[hex(x) for x in jt_gs_tgt]}")
    lines.append(f"  effecttype 跳表 0x6f1e1584[6]  = {[hex(x) for x in jt_eff_tgt]}")
    lines.append(f"  近似倒数 LUT 0x6f952fc0[256×4B] sha256 = {recip_sha}")
    lines.append(f"  常量：0x6f956ab0={c_255}f  0x6fb78224={c_tt_cap_data}  0x6fa67a48={c_tt_cap_rdata}  "
                 f"0x6fb6a508=0x{c_img_col:08x}  0x6fbb81d4(.bss零初值)={c_zero_bss}")
    key_strs = [
        ("DayLength", 0x6F9746E4), ("Dawn", 0x6F9746F0), ("Dusk", 0x6F9746F8), ("DayHours", 0x6F974700),
        ("EffectDeathTime", 0x6F9C3864),
        ("Splats" + BS + "LightningData", 0x6FA5A6D0),
        ("TerrainArt" + BS + "Weather", 0x6FA599D0),
        ("Splats" + BS + "UberSplatData", 0x6FA52EAC),
        ("ReplaceableTextures" + BS + "Shadows" + BS, 0x6FA5919C),
        ("WESTRING_WARNING_BADWEATHEREFFECT", 0x6FA59A44),
    ]
    str_bad = []
    for txt, va in key_strs:
        got = pe.cstr(va)
        lines.append(f"  串 0x{va:08x} = {got!r}")
        if got != txt:
            str_bad.append((hex(va), got, txt))

    chk("jt_gamestate_19keys", jt_gs_idx == [0, 1, 6, 6, 6, 2, 6, 3, 4, 6, 6, 6, 6, 6, 6, 5] and jt_gs_tgt[0] == 0x6F26B571, str(jt_gs_idx))
    chk("jt_effecttype_6arms", jt_eff_tgt == [0x6F1E1530, 0x6F1E153C, 0x6F1E1548, 0x6F1E1554, 0x6F1E1560, 0x6F1E156C], str(jt_eff_tgt))
    chk("const_values", c_255 == 255.0 and c_tt_cap_data == 100 and c_tt_cap_rdata == 100 and c_img_col == 0xFFFFFFFF and c_zero_bss,
        f"{c_255},{c_tt_cap_data},{hex(c_img_col)},{c_zero_bss}")
    chk("key_strings_10", len(str_bad) == 0, str(str_bad))

    # 4) 三份 SLK 读器静态列注册序 vs 生效 SLK 盘面表头
    lines.append("")
    lines.append("## 4 SLK 读器静态列序 vs 盘面 MPQ 生效 SLK 首行列头")

    slk_cases = [
        ("LightningData", "Splats" + BS + "LightningData.slk",
         "FUN_6f766cb0(mov edx, 单例[0x6fbee124] 0x38B)",
         extract_mov_edx_cstrs(pe, 0x6F766CB0, 0x200), None, 13, ["version"]),
        ("Weather", "TerrainArt" + BS + "Weather.slk",
         "FUN_6f744520(键列 effectID + .rdata 指针表 0x6fa59728..0x6fa597d8, 单例[0x6fbed484] 0x1ccB)",
         extract_ptr_table_cstrs(pe, 0x6FA59728, 0x6FA597D8), "effectID", 44, ["particles"]),
        ("UberSplatData", "Splats" + BS + "UberSplatData.slk",
         "FUN_6f766f90(mov edx, 由 FUN_6f7656c0 调, 单例[0x6fbee134] 0x5cB)",
         extract_mov_edx_cstrs(pe, 0x6F766F90, 0x280), None, 22, ["version", "InBeta"]),
    ]
    for label, mpq_rel, desc, reg_cols, key_col, expect_n, expect_unreg in slk_cases:
        src, data = res_map[mpq_rel]
        mx, my, hdr, rows = parse_slk(data)
        reg_set = set(reg_cols) | ({key_col} if key_col else set())
        unreg = [h for h in hdr if h not in reg_set]
        unknown_reg = [c for c in reg_cols if c not in set(hdr)]
        lines.append(f"  [{label}] {mpq_rel} ({src}): {mx} 列 × {len(rows)} 数据行 | {desc}")
        lines.append(f"    盘面表头 ({len(hdr)}): {hdr}")
        lines.append(f"    读器注册列序 ({len(reg_cols)}" + (f" + 键列 {key_col}" if key_col else "") + f"): {reg_cols}")
        lines.append(f"    盘面未读列: {unreg}；读器缺盘面列: {unknown_reg}")
        lines.append(f"    首行/末行 ID: {rows[0]} .. {rows[-1]} (全 {len(rows)} 行: {rows[:8]}...)")
        chk(f"slk_{label.lower()}_cols",
            len(reg_cols) == expect_n and not unknown_reg and unreg == expect_unreg,
            f"reg={len(reg_cols)} unreg={unreg} unk={unknown_reg}")

    passed = sum(1 for _, ok, _ in checks if ok)
    lines.append("")
    lines.append(f"## 自检汇总：{passed} / {len(checks)}")
    for name, ok, det in checks:
        lines.append(f"  [{'PASS' if ok else 'FAIL'}] {name}: {det}")

    text = NL.join(lines) + NL
    h = sha256_bytes(text.encode("utf-8"))
    print(f"checks: {passed} / {len(checks)}")
    print(f"sha256 {h}")
    if passed != len(checks):
        for name, ok, det in checks:
            if not ok:
                print(f"FAIL {name}: {det}")
        sys.exit(1)
    if write:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"written {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
