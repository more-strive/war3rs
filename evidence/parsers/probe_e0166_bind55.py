# probe_e0166_bind55.py v1 — E-0166 F-BIND55 槽55 字段级对表（零桥：raw 定点提取 + 本地 MPQ FDF 帧树 + 三元组对表 + 断言）
# 任务（取证窗丙，E-0166）：
#   C1 CMainMenu 槽55 FUN_6f2be270 逐按钮「名字→screen 字段偏移→FDF 帧」三元组
#   C2 CSinglePlayerMenu 槽55 FUN_6f2bf6c0 同法（SinglePlayerMenu.fdf）
#   C3 CScoreScreen 槽55 FUN_6f2bed30 逐字段（ScoreScreen.fdf）
#   C4 MainMenu 版本戳串（"%d.%d.%d.%d"/"Feb 11 2016"/"14:40:13"）装载与显示面
#   机制面：FUN_6f09ef40/FUN_6f09f000/FUN_6f0a01d0 两层查名寄存器流（E-0163 沿留「名→哈希计算位」收口）
# 输入 raw（subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261112014252-e166a-bind55-fields-253c.json（16 调用：三屏槽55+助手汇编、C4/SP 体、GetOrAdd+callers）
#   out-20261112014636-e166b-names-regflow-iv9r.json（12 调用：查名原语汇编+名字串字节）
#   out-20261112015205-e166c-innermap-strings-bk8u.json（5 调用：内层查名体+SS 截断名串）
#   out-20261110134412-e64a-overrides-nrdw.json（E-0064 51 伪码复用：三屏槽55 伪码 idx 42/44/43）
#   out-20261110135412-e70b-helpers-7x1o.json（E-0070 17 体复用：FUN_6f09ef40/6f09c700/6f2c3840 伪码 idx 0/1/13）
# 用法: python -X utf8 probe_e0166_bind55.py <安装根目录> <输出摘要.txt>
import hashlib
import json
import os
import re
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import probe_e22c_explode as ex
from probe_e0042_uidref import ARCHIVES, Mpq, strip_block_comments

# 生效链（E-0130 契约：键 8>3>1>0 = War3Patch > War3xLocal > War3x > war3）
EFF_CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
# E-0025 explode 表区 raw（probe_e0130 同源；0x08 扇区解压用）
E6_RAW = os.path.join(RAW_DIR_RAW := os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw"),
                      "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAW_DIR_RAW, "out-20261110045010-e22a-explode3-eive.json")


def explode_tables():
    e6p, e22p = E6_RAW, E22_RAW
    c40z = ex.hex_of(e6p, 8)
    return (ex.hex_of(e6p, 4)[:0x40], ex.hex_of(e6p, 5)[:0x40], ex.hex_of(e6p, 6)[:0x10],
            ex.hex_of(e6p, 7)[:0x20], c40z[:0x10], c40z[0x10:0x20],
            ex.hex_of(e6p, 9)[:0x100], ex.hex_of(e22p, 1)[:0x200])


def read_effective(install_root, name, tables):
    """E-0130 生效链按名读取（zlib 0x02 / explode 0x08 双解压，probe_e0042 read 仅 0x02 之补）。"""
    for arch in EFF_CHAIN:
        m = Mpq(os.path.join(install_root, arch))
        bi = m.find(name)
        if bi is None:
            continue
        off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
        n = (d8 + m.sector - 1) // m.sector
        key = m.c.hash_string(os.path.basename(name).encode("ascii"), 3)
        if fl & 0x20000:
            key = ((off + key) ^ d8) & 0xFFFFFFFF
        m.f.seek(off)
        raw = bytearray(m.f.read(d4))
        tbl = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tbl)
        out = bytearray()
        for k in range(n):
            data = bytearray(raw[table[k]: table[k + 1]])
            if fl & 0x10000:
                m.c.decrypt(data, (key + k) & 0xFFFFFFFF)
            real = m.sector if k != n - 1 else (d8 & (m.sector - 1) or m.sector)
            if len(data) == real:
                out += data
                continue
            if data[0] == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            elif data[0] == 0x08:
                d = ex.Explode(tables, bytes(data[1:]))
                d.buf = data[3]
                d.avail = 0
                out += d.decode()
            else:
                raise AssertionError("压缩标记 %#x 未支持（%s @%s）" % (data[0], name, arch))
        if len(out) != d8:
            raise AssertionError("%s @%s 展开长度 %d != %d" % (name, arch, len(out), d8))
        return arch, bytes(out)
    raise AssertionError("生效链未命中 %s" % name)

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_MPQ_SHA256 = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c"  # E-0006/E-0042 基准档
RAW = {
    "e166a": "out-20261112014252-e166a-bind55-fields-253c.json",
    "e166b": "out-20261112014636-e166b-names-regflow-iv9r.json",
    "e166c": "out-20261112015205-e166c-innermap-strings-bk8u.json",
    "e166d": "out-20261112020041-e166d-ctors-34dg.json",
    "e64a": "out-20261110134412-e64a-overrides-nrdw.json",
    "e70b": "out-20261110135412-e70b-helpers-7x1o.json",
}
RAW_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")

# ── 预期表（从 raw 汇编/伪码导出；探针断言锁定） ──
# MainMenu 基址寄存器 EBX（MOV EBX, ECX @0x6f2be29e）
MM_BARE = [  # (名字串地址, 名字, 字段或用途)
    ("0x6f985424", "RealmButton", "+0x22c"),
    ("0x6f97ede4", "ControlLayer", "+0x21c"),
    ("0x6f982eb0", "WarCraftIIILogo", "+0x20c"),
    ("0x6f985448", "RealmSelect", "+0x220"),
    ("0x6f985454", "RealmListContainer", "temp(+0x2d 锚点装配 FUN_6f0bd750)"),
]
MM_HELPER = [  # FUN_6f2c3840(name, id, enable) → 字段
    ("SinglePlayerButton", 0x0, "+0x224"),
    ("BattleNetButton", 0x1, "+0x228"),
    ("LocalAreaNetworkButton", 0x3, "+0x230"),
    ("OptionsButton", 0x4, "+0x234"),
    ("CreditsButton", 0x5, "+0x238"),
    ("ExitButton", 0xc, "+0x23c"),
    ("RealmSelectOKButton", 0x12, "+0x240"),
    ("RealmSelectCancelButton", 0x13, "+0x244"),
]
# SinglePlayer 基址寄存器 EDI（函数序言 MOV EDI, ECX）
SP_BARE = [
    ("0x6f986058", "CancelPanel", "+0x2b8"),
    ("0x6f986064", "MainPanel", "+0x290"),
    ("0x6f986070", "ProfileNameText", "+0x2b4"),
    ("0x6f97ee84", "ProfileButton", "+0x2b0"),
    ("0x6f9860dc", "ViewReplayBackdrop", "+0x2a0"),
    ("0x6f9860f0", "SkirmishBackdrop", "+0x2a8"),
    ("0x6f986110", "ProfilePanel", "+0x278 (经 FUN_6f0a1160)"),
    ("0x6f986120", "NewProfileEditBox", "+0x27c (经 FUN_6f2ac470)"),
    ("0x6f986134", "ProfileListContainer", "temp(+0x2d 锚点装配 FUN_6f0bd750)"),
]
SP_HELPER = [  # FUN_6f2c38c0(name, id) → 字段
    ("CancelButton", 0x6, "+0x2bc"),
    ("CampaignButton", 0x0, "+0x294"),
    ("LoadSavedButton", 0x1, "+0x298"),
    ("ViewReplayButton", 0x2, "+0x29c"),
    ("SkirmishButton", 0x3, "+0x2a4"),
    ("CustomCampaignButton", 0x4, "+0x2ac"),
    ("AddProfileButton", 0x7, "+0x284 (经 FUN_6f2ac530)"),
    ("DeleteProfileButton", 0x8, "+0x288 (经 FUN_6f2ac530)"),
    ("SelectProfileButton", 0x9, "+0x28c (经 FUN_6f2ac530)"),
]
# ScoreScreen 基址寄存器 EBX
SS_BARE = [
    ("0x6f985a4c", "ScoreScreenPageTab", "+0x24c"),
    ("0x6f985a60", "ScoreScreenBackground", "+0x250"),
    ("0x6f985ac8", "ScoreScreenTeamsButton", "+0x1f4 (事件 id 10 经 FUN_6f0ac5f0)"),
    ("0x6f985ae0", "ScoreScreenTabTextSelected", "+0x258"),
    ("0x6f985940", "ScoreScreenSaveReplayButton", "+0x280 (事件 id 0xb 经 FUN_6f0bf020)"),
    ("0x6f98595c", "ScoreScreenReplaySavedButton", "+0x284 (vt+0x10c(0) 禁用+vt+0xd0 显示)"),
    ("0x6f98592c", "ScoreScreenOkButton", "+0x278 (事件 id 0xd 经 FUN_6f0bf020)"),
    ("0x6f985afc", "ScoreScreenTeamColorButton", "+0x27c (事件 id 0xe 经 FUN_6f0bf020)"),
    ("0x6f985bbc", "ScoreScreenElapsedTimeValue", "+0x28c (SetText(\"%u:%02u:%02u\") 目标)"),
]
SS_LOOPS = [
    ("ScoreScreenTabButton%d", 4, "+0x1b8+i*4", "事件 id i 经 FUN_6f0bf020"),
    ("ScoreScreen5ColumnButton%d", 5, "+0x1cc+i*4", "事件 id i+5 经 FUN_6f0ac5f0"),
    ("ScoreScreen4ColumnButton%d", 4, "+0x1e4+i*4 (i≠4 分支)", "事件 id i+5 经 FUN_6f0ac5f0"),
]
SS_APPEND = [  # 动态数组 this+0x264（计数 +0x260/容量 +0x25c/池粒度 +0x268/扩容 FUN_6f2df6c0）按序追加
    ("0x6f985b30", "ScoreScreenTabText0"),
    ("0x6f98597c", "ScoreScreenTabButton0"),
    ("0x6f985b44", "ScoreScreenTabText1"),
    ("0x6f985994", "ScoreScreenTabButton1"),
    ("0x6f985b58", "ScoreScreenTabText2"),
    ("0x6f9859ac", "ScoreScreenTabButton2"),
    ("0x6f985b6c", "ScoreScreenTabText3"),
    ("0x6f9859c4", "ScoreScreenTabButton3"),
    ("0x6f985b80", "ScoreScreenElapsedTimeLabel"),
    ("0x6f985b9c", "ScoreScreenTeamColorBackdrop"),
]
MM_FDF = "UI\\FrameDef\\Glue\\MainMenu.fdf"
SP_FDF = "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf"
SS_FDF = "UI\\FrameDef\\Glue\\ScoreScreen.fdf"

FRAME_RE = re.compile(r'^\s*Frame\s*"([^"]+)"\s*"([^"]+)"')


def load_results(tag):
    path = os.path.join(RAW_DIR, RAW[tag])
    with open(path, "rb") as fh:
        d = json.load(fh)
    out = []
    for r in d["results"]:
        j = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], j))
    return out


def check_subjects(tag, results, checks):
    ok = 0
    for want_tool, want_proc in checks:
        for call, j in results:
            if call.get("tool") == want_tool and call.get("args", {}).get("procedure") == want_proc:
                assert j["subject"]["digest"]["sha256"] == GAME_DLL_SHA256, \
                    "%s %s subject mismatch" % (tag, want_proc)
                ok += 1
                break
        else:
            raise AssertionError("%s: missing %s %s" % (tag, want_tool, want_proc))
    return ok


def cstrings(blob):
    """read_bytes bytes_hex → {地址: 'ascii 串'}（NUL 终止，≥2 字符）"""
    nr = blob["normalized_result"]
    b = bytes.fromhex(nr["bytes_hex"])
    base = int(nr["address"], 16)
    out = {}
    off = 0
    while off < len(b):
        end = b.find(b"\x00", off)
        if end == -1:
            end = len(b)
        s = b[off:end]
        if len(s) >= 2:
            try:
                out["0x%08x" % (base + off)] = s.decode("ascii")
            except UnicodeDecodeError:
                pass
        off = end + 1
    return out


def extract_bare_lookup_sites(asm_text):
    """扫汇编行序：`MOV ECX, <imm>` 且下一非空行 `CALL 0x6f09ef40` → 站点(站址, 名字串地址)。
    裸查名统一形状：XOR EDX, EDX（=纯查门 0）/ MOV ECX, imm（=名字串指针）/ CALL。"""
    lines = [l for l in asm_text.splitlines() if l.strip()]
    sites = []
    for i in range(len(lines) - 1):
        m = re.match(r"^(0x[0-9a-f]+): MOV ECX, (0x[0-9a-f]+)$", lines[i])
        if m and lines[i + 1].endswith("CALL 0x6f09ef40"):
            sites.append((m.group(1), m.group(2)))
    return sites


def scan_frames(text):
    decls = []
    depth = 0
    balanced = True
    for i, line in enumerate(text.splitlines(), 1):
        m = FRAME_RE.match(line)
        if m:
            decls.append((depth, m.group(1), m.group(2), i))
        for ch in line:
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
                if depth < 0:
                    balanced = False
                    depth = 0
    if depth != 0:
        balanced = False
    return decls, balanced


def main(install_root, out_txt):
    L = []
    asserts = []

    def A(cond, label):
        asserts.append((bool(cond), label))
        if not cond:
            L.append("# FAIL %s" % label)

    # ── 0. raw 面板 ──
    R = {t: load_results(t) for t in RAW}
    A(len(R["e166a"]) == 16, "e166a 16 调用")
    A(len(R["e166b"]) == 12, "e166b 12 调用")
    A(len(R["e166c"]) == 5, "e166c 5 调用")
    A(len(R["e166d"]) == 2, "e166d 2 调用")
    A(len(R["e64a"]) == 51, "e64a 51 调用（E-0064 复用）")
    A(len(R["e70b"]) == 17, "e70b 17 调用（E-0070 复用）")
    n = 0
    for tag, res in R.items():
        for _call, j in res:
            assert j["subject"]["digest"]["sha256"] == GAME_DLL_SHA256, "%s subject 漂移" % tag
            n += 1
    L.append("raw subject 钉 Game.dll e04d1716…: %d/%d 份调用全部一致" % (n, n))

    def get(tag, tool, proc):
        for call, j in R[tag]:
            if call["tool"] == tool and call.get("args", {}).get("procedure") == proc:
                return j["normalized_result"]
        raise AssertionError("%s 缺 %s %s" % (tag, tool, proc))

    pc = lambda p: get("e64a", "procedure_pseudo_code", p)
    asm_a = lambda p: get("e166a", "procedure_assembly", p)
    pc_a = lambda p: get("e166a", "procedure_pseudo_code", p)
    asm_b = lambda p: get("e166b", "procedure_assembly", p)
    pc_c = lambda p: get("e166c", "procedure_pseudo_code", p)

    # ── 1. 查名机制两层定案（E-0163 沿留收口） ──
    ef40_asm = asm_b("0x6f09ef40")
    f000_asm = asm_b("0x6f09f000")
    inner_pc = pc_c("0x6f0a01d0")
    A("MOV dword ptr [EBP + -0x4], ECX" in f000_asm, "FUN_6f09f000 保存 in_ECX(名字串)→[EBP-4]")
    A("MOV ESI, EDX" in f000_asm, "FUN_6f09f000 in_EDX=粗键（调用站恒 XOR EDX,EDX=0）")
    A("CMP dword ptr [ECX], ESI" in f000_asm, "外层桶步进按粗键比首字段")
    A("PUSH dword ptr [EBP + -0x4]" in f000_asm and "CALL 0x6f0a01d0" in f000_asm,
      "外层命中→FUN_6f0a01d0(节点+0x18, 名字)")
    A("MOV EAX, dword ptr [EAX + 0x18]" in ef40_asm, "FUN_6f09ef40 取内层节点+0x18=帧指针")
    A("Ordinal_590" in inner_pc, "FUN_6f0a01d0 用 Ordinal_590(名) 计哈希")
    A("Ordinal_508" in inner_pc and "0x7fffffff" in inner_pc, "内层比名=Ordinal_508(存名,查名,0x7fffffff)==0")
    A("*(uint **)(*(int *)(in_ECX + 0x1c) + 8 + (uVar2 & *(uint *)(in_ECX + 0x24)) * 0xc)" in inner_pc,
      "内层=TSHashTable 布局（+0x1c 桶/+0x24 掩码，桶项 0xc——E-0161 同构）")

    # ── 2. 三屏槽55 汇编裸查名站提取+断言 ──
    mm_asm, sp_asm, ss_asm = asm_a("0x6f2be270"), asm_a("0x6f2bf6c0"), asm_a("0x6f2bed30")
    mm_sites = extract_bare_lookup_sites(mm_asm)
    sp_sites = extract_bare_lookup_sites(sp_asm)
    ss_sites = extract_bare_lookup_sites(ss_asm)
    A(len(mm_sites) == len(MM_BARE), "MainMenu 裸查名站 %d==%d" % (len(mm_sites), len(MM_BARE)))
    A(len(sp_sites) == len(SP_BARE), "SinglePlayer 裸查名站 %d==%d" % (len(sp_sites), len(SP_BARE)))
    A(len(ss_sites) == len(SS_BARE) + len(SS_APPEND), "ScoreScreen 裸查名站 %d==%d（12 单存+10 数组追加）"
      % (len(ss_sites), len(SS_BARE) + len(SS_APPEND)))
    for (site, addr), (want_addr, _n, _f) in zip(mm_sites, MM_BARE):
        A(addr == want_addr, "MM 站 %s 名串址 %s==%s" % (site, addr, want_addr))
    for (site, addr), (want_addr, _n, _f) in zip(sp_sites, SP_BARE):
        A(addr == want_addr, "SP 站 %s 名串址 %s==%s" % (site, addr, want_addr))
    ss_want = [("0x6f985a4c",), ("0x6f985a60",), ("0x6f985ac8",), ("0x6f985ae0",),
               ("0x6f985940",), ("0x6f98595c",), ("0x6f98592c",), ("0x6f985afc",),
               ("0x6f985b30",), ("0x6f98597c",), ("0x6f985b44",), ("0x6f985994",),
               ("0x6f985b58",), ("0x6f9859ac",), ("0x6f985b6c",), ("0x6f9859c4",),
               ("0x6f985b80",), ("0x6f985b9c",), ("0x6f985bbc",)]
    for (site, addr), (want_addr,) in zip(ss_sites, ss_want):
        A(addr == want_addr, "SS 站 %s 名串址 %s==%s" % (site, addr, want_addr))

    # 字段存储断言（伪码锚行；偏移写站形 `MOV dword ptr [EBX/EDI + off], ESI/EAX` 或伪码 `*(in_ECX + off)`）
    mm_pc, sp_pc, ss_pc = pc("0x6f2be270"), pc("0x6f2bf6c0"), pc("0x6f2bed30")
    for off in (0x224, 0x228, 0x230, 0x234, 0x238, 0x23c, 0x22c, 0x21c, 0x20c, 0x220, 0x240, 0x244, 0x24c, 0x248):
        A(("+ 0x%x) = " % off) in mm_pc or ("+ %d) = " % off) in mm_pc, "MM 伪码字段写 +0x%x" % off)
    for off in (0x2b8, 0x2bc, 0x290, 0x2b4, 0x294, 0x298, 0x29c, 0x2a4, 0x2ac, 0x2b0, 0x2a0, 0x2a8):
        A(("+ 0x%x) = " % off) in sp_pc or ("+ %d) = " % off) in sp_pc, "SP 伪码字段写 +0x%x" % off)
    # SP 档案族五字段经引用计数 setter（ECX=目标址，体 `*in_ECX = param_1`）：断言汇编 LEA 目标
    for lea in ("LEA ECX, [EDI + 0x278]", "LEA EBX, [EDI + 0x27c]", "LEA ECX, [EDI + 0x280]",
                "LEA ECX, [EDI + 0x284]", "LEA ECX, [EDI + 0x288]", "LEA ECX, [EDI + 0x28c]"):
        A(lea in sp_asm, "SP setter 目标 %s" % lea)
    for off in (0x24c, 0x250, 0x1f4, 0x258, 0x280, 0x284, 0x278, 0x27c, 0x28c):
        A(("+ 0x%x) = " % off) in ss_pc or ("+ %d) = " % off) in ss_pc, "SS 伪码字段写 +0x%x" % off)
    A("piVar8 = (int *)(in_ECX + 0x1b8)" in ss_pc, "SS Tab 循环基址 +0x1b8")
    A("piVar8 = (int *)(in_ECX + 0x1e4)" in ss_pc, "SS 列循环基址 +0x1e4")
    A("ScoreScreenTabButton%d" in ss_pc and ss_pc.count("ScoreScreen5ColumnButton%d") == 1
      and ss_pc.count("ScoreScreen4ColumnButton%d") == 1, "SS 三批名 fmt 在伪码")
    A("piVar8[-6] = iVar3" in ss_pc, "SS 5Col 写站 piVar8[-6]=+0x1cc+i*4")
    A(ss_pc.count("FUN_6f2df6c0") == 10 and ss_pc.count("0x264) + iVar3 * 4") == 10,
      "SS 动态数组追加×10（+0x264）")
    A("%u:%02u:%02u" in ss_pc, "SS 时间 fmt 在伪码")

    # 名字串字节断言（e166b/e166c read_bytes）
    strings = {}
    for _call, j in R["e166b"]:
        if _call["tool"] == "read_bytes":
            strings.update(cstrings(j))
    for _call, j in R["e166c"]:
        if _call["tool"] == "read_bytes":
            strings.update(cstrings(j))
    expect_names = {
        "0x6f985424": "RealmButton", "0x6f97ede4": "ControlLayer", "0x6f982eb0": "WarCraftIIILogo",
        "0x6f985448": "RealmSelect", "0x6f985454": "RealmListContainer",
        "0x6f986058": "CancelPanel", "0x6f986064": "MainPanel", "0x6f986070": "ProfileNameText",
        "0x6f97ee84": "ProfileButton", "0x6f9860dc": "ViewReplayBackdrop", "0x6f9860f0": "SkirmishBackdrop",
        "0x6f986110": "ProfilePanel", "0x6f986120": "NewProfileEditBox", "0x6f986134": "ProfileListContainer",
        "0x6f98592c": "ScoreScreenOkButton", "0x6f985940": "ScoreScreenSaveReplayButton",
        "0x6f98595c": "ScoreScreenReplaySavedButton", "0x6f98597c": "ScoreScreenTabButton0",
        "0x6f985994": "ScoreScreenTabButton1", "0x6f9859ac": "ScoreScreenTabButton2",
        "0x6f9859c4": "ScoreScreenTabButton3", "0x6f985a4c": "ScoreScreenPageTab",
        "0x6f985a60": "ScoreScreenBackground", "0x6f985a78": "ScoreScreenTabButton%d",
        "0x6f985a90": "ScoreScreen5ColumnButton%d", "0x6f985aac": "ScoreScreen4ColumnButton%d",
        "0x6f985ac8": "ScoreScreenTeamsButton", "0x6f985ae0": "ScoreScreenTabTextSelected",
        "0x6f985afc": "ScoreScreenTeamColorButton", "0x6f985b30": "ScoreScreenTabText0",
        "0x6f985b44": "ScoreScreenTabText1", "0x6f985b58": "ScoreScreenTabText2",
        "0x6f985b6c": "ScoreScreenTabText3", "0x6f985b80": "ScoreScreenElapsedTimeLabel",
        "0x6f985b9c": "ScoreScreenTeamColorBackdrop", "0x6f985bbc": "ScoreScreenElapsedTimeValue",
        "0x6f985bd8": "%u:%02u:%02u", "0x6f98543c": "%d.%d.%d.%d",
        "0x6f985430": "14:40:13", "0x6f963558": "Feb 11 2016",
    }
    for addr, want in expect_names.items():
        A(strings.get(addr) == want, "串@%s==%r（得 %r）" % (addr, want, strings.get(addr)))

    # helper 族伪码形状（e70b 复用 + e166a 助手汇编）
    A('FUN_6f09ef40()' in get("e70b", "procedure_pseudo_code", "0x6f2c3840")
      and "param_2" in get("e70b", "procedure_pseudo_code", "0x6f2c3840"),
      "FUN_6f2c3840=查名+FUN_6f0bf020 注册+vt+0x10c 使能+音频")
    h3840 = asm_a("0x6f2c3840")
    A("XOR EDX, EDX" in h3840 and "MOV ECX, dword ptr [EBP + 0x8]" in h3840,
      "FUN_6f2c3840 内查名实参形（EDX=0/ECX=栈参名字）")

    # ── 3. C4 版本戳链断言 ──
    st = pc_a("0x6f0aa130")
    A('CTextFrame.cpp' in st and 'Ordinal_507' in st and 'Ordinal_506' in st and 'Ordinal_501' in st,
      "FUN_6f0aa130=CTextFrame::SetText（断言串 CTextFrame.cpp:0x221；strlen/intern/strcpy+脏位+0x1e4/+0x1e8/+0x1ec）")
    fac = pc_a("0x6f0a9560")
    A('CTextFrame.cpp' in fac and '0x240' in fac and 'FUN_6f0a9000' in fac,
      "FUN_6f0a9560=CTextFrame 工厂（Ordinal_401(0x240)+FUN_6f0a9000 构造）")
    A("PUSH 0x6f985430" in mm_asm and "PUSH 0x6f963558" in mm_asm and "PUSH 0xcc10" in mm_asm
      and "PUSH 0x6f98543c" in mm_asm and "CALL 0x6f1205d4" in mm_asm,
      "MM 版本串 wsprintf：fmt %d.%d.%d.%d + 1,0x1b,0,0xcc10 + 死参 Feb 11 2016/14:40:13")
    A(mm_asm.index("PUSH 0x6f985430") < mm_asm.index("PUSH 0x6f963558") < mm_asm.index("PUSH 0xcc10")
      < mm_asm.index("PUSH 0x6f98543c"),
      "MM 版本串 vararg 推栈序（14:40:13→Feb 11 2016→0xcc10→…→fmt）")
    A("MOV ECX, dword ptr [EBX + 0x24c]" in mm_asm and mm_asm.index("MOV ECX, dword ptr [EBX + 0x24c]")
      < mm_asm.index("CALL 0x6f0aa130"),
      "SetText ECX=[this+0x24c]（代码建 CTextFrame）")
    A("CALL 0x6f0a9560" in mm_asm, "MM this+0x24c=FUN_6f0a9560(0) 代码建帧")
    A("FUN_6f0bd8a0(8,in_ECX + 0xb4,8,0xbc54fdf4,0,1)" in mm_pc, "MM 版本文本帧锚点装配 FUN_6f0bd8a0(8,…)")
    A("FUN_6f0a93e0(8)" in mm_pc and "FUN_6f0a9fc0(2)" in mm_pc, "MM 版本文本帧旗标 8/对齐 2")
    A("DAT_6fbe55a8 != '\\0'" in mm_pc, "MM 版本文本帧+WarCraftIIILogo 条件显示门 DAT_6fbe55a8")
    A("MOV ECX, dword ptr [ESI + 0x28c]" in ss_asm and ss_asm.index("MOV ECX, dword ptr [ESI + 0x28c]")
      < ss_asm.index("CALL 0x6f0aa130"), "SS 时间 SetText ECX=[this+0x28c]")
    A('FUN_6f7714c1' in ss_pc, "SS 时间源=FUN_6f7714c1（double→u64 换算尾）")
    g = pc_a("0x6f029ab0")
    A("FUN_6f313340" in g, "FUN_6f029ab0 读判定经 FUN_6f313340（FixedString/网关面）")

    # ── 4. FDF 帧树（本地 MPQ，E-0130 生效链；0x08 explode 扇区走 E-0025 表区）──
    base_path = os.path.join(install_root, "war3.mpq")
    h = hashlib.sha256()
    with open(base_path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    A(h.hexdigest() == WAR3_MPQ_SHA256, "war3.mpq 基准哈希")
    tables = explode_tables()
    trees = {}
    eff = {}
    for doc in (MM_FDF, SP_FDF, SS_FDF):
        arch, data = read_effective(install_root, doc, tables)
        decls, balanced = scan_frames(strip_block_comments(data.decode("utf-8", "replace")))
        trees[doc] = decls
        eff[doc] = (arch, len(data), hashlib.sha256(data).hexdigest())
        A(balanced, "%s 括号平衡（生效档@%s）" % (doc, arch))
    L.append("")
    for doc in (MM_FDF, SP_FDF, SS_FDF):
        decls = trees[doc]
        arch, size, sha = eff[doc]
        top = "; ".join("%s \"%s\"@L%d" % (t, n, ln) for d, t, n, ln in decls if d == 0)
        by_depth = {}
        for d, _t, _n, _ln in decls:
            by_depth[d] = by_depth.get(d, 0) + 1
        L.append("== FDF %s 生效档@%s %dB sha256 %s…：帧声明 %d，深度分布 %s ==" % (
            doc.split("\\")[-1], arch, size, sha[:16], len(decls), dict(sorted(by_depth.items()))))
        L.append("顶层: %s" % top)
        L.append("[frame tree] # depth\ttype\tname\tline")
        for d, t, n, ln in decls:
            L.append("%d\t%s\t%s\t%d" % (d, t, n, ln))
        L.append("")
    A(eff[MM_FDF][0] == "War3xLocal.mpq" and len(trees[MM_FDF]) == 84,
      "MainMenu.fdf 生效档=War3xLocal 84 帧声明（war3.mpq 基档同数——E-0124 语料树为基档版）")
    A(eff[SP_FDF][0] == "War3xLocal.mpq" and len(trees[SP_FDF]) == 44,
      "SinglePlayerMenu.fdf 生效档=War3xLocal 44 帧声明（基档 41——Local 增 CustomCampaignButton 族）")
    A(eff[SS_FDF][0] == "War3xLocal.mpq" and len(trees[SS_FDF]) == 80,
      "ScoreScreen.fdf 生效档=War3xLocal 80 帧声明（基档 73 计数还受 Frame 无空格声明漏计影响——TabTextSelected 即 `Frame\"TEXT\"` 形）")

    def fdf_hit(doc, name):
        return [(d, t) for d, t, fn, _ln in trees[doc] if fn == name]

    # ── 5. 三元组对表输出 ──
    L.append("== ① CMainMenu 槽55 FUN_6f2be270（名字→字段→FDF 帧）==")
    L.append("[helper 族] FUN_6f2c3840(name,id,enable)=FUN_6f09ef40 查名+FUN_6f0bf020(id,this,1) 注册+vt+0x10c(enable)+FUN_6f7c0920 音频")
    for name, eid, field in MM_HELPER:
        hit = fdf_hit(MM_FDF, name)
        L.append("%-24s id=%-4s → %-8s → %s" % (name, eid, field, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    L.append("[裸查名族] FUN_6f09ef40(name)")
    for addr, name, field in MM_BARE:
        hit = fdf_hit(MM_FDF, name)
        L.append("%-24s @%s → %-40s → %s" % (name, addr, field, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    L.append("CTextFrame(代码建, FUN_6f0a9560(0))   → +0x24c   → 非 FDF 帧（版本串文本帧，见 ④）")
    L.append("FUN_6f0909c0(0,0,0) 子屏递归工厂    → +0x248   → 非 FDF 帧（工厂递归面 E-0059/E-0064）")
    L.append("")
    L.append("== ② CSinglePlayerMenu 槽55 FUN_6f2bf6c0（名字→字段→FDF 帧）==")
    L.append("[helper 族] FUN_6f2c38c0(name,id)=查名+FUN_6f0bf020 注册（无使能位）")
    for name, eid, field in SP_HELPER:
        hit = fdf_hit(SP_FDF, name)
        L.append("%-22s id=%-3s → %-32s → %s" % (name, eid, field, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    L.append("[裸查名族]")
    for addr, name, field in SP_BARE:
        hit = fdf_hit(SP_FDF, name)
        L.append("%-22s @%s → %-40s → %s" % (name, addr, field, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    L.append("FUN_6f0909c0(0,0,0) 子屏递归工厂   → +0x280   → 非 FDF 帧（经 FUN_6f2ac4d0 存）")
    L.append("")
    L.append("== ③ CScoreScreen 槽55 FUN_6f2bed30（名字→字段→FDF 帧）==")
    for addr, name, field in SS_BARE:
        hit = fdf_hit(SS_FDF, name)
        L.append("%-30s @%s → %-52s → %s" % (name, addr, field, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    for fmt, cnt, field, note in SS_LOOPS:
        hits = [fdf_hit(SS_FDF, fmt % i) for i in range(cnt)]
        ok = all(h for h in hits)
        types = sorted({h[0][1] for h in hits if h})
        L.append("%-30s ×%-d → %-28s → %s（%s）" % (fmt, cnt, field, ("FDF %s" % "/".join(types)) if ok else "MISS", note))
    L.append("[动态数组 this+0x264 追加序]（计数+0x260/容量+0x25c/粒度+0x268/扩容 FUN_6f2df6c0）")
    for addr, name in SS_APPEND:
        hit = fdf_hit(SS_FDF, name)
        L.append("  %-30s @%s → %s" % (name, addr, ("FDF %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    L.append("")
    L.append("== ④ C4 版本戳串装载显示面（E-0064 未决⑦闭合）==")
    L.append("格式化: Ordinal_578(buf,0x100,\"%d.%d.%d.%d\",1,0x1b,0,0xcc10,\"Feb 11 2016\",\"14:40:13\") @0x6f2be4ac..4d7")
    L.append("  → 运行期文本=\"1.27.0.52240\"；\"Feb 11 2016\"@0x6f963558/\"14:40:13\"@0x6f985430 为压栈死参（4×%d 不消费，字节级推栈序在档）")
    L.append("存储: 无 screen 字段——FUN_6f0aa130=CTextFrame::SetText 直写文本帧字段（+0x1e4 长/+0x1e8 intern 串/+0x1ec 指针+脏位组+0x224/+0x22c/+0x230/+0x23c）")
    L.append("显示帧: 代码建 CTextFrame（FUN_6f0a9560(0)→MainMenu this+0x24c），锚点 FUN_6f0bd8a0(8,this+0xb4,8,0xbc54fdf4≈-0.0082f,0,1)+旗标 FUN_6f0a93e0(8)+对齐 FUN_6f0a9fc0(2)；")
    L.append("  与 WarCraftIIILogo(this+0x20c) 同受 DAT_6fbe55a8!=0 显示门——非 FDF 帧、非窗口标题")
    L.append("SS 同族消费: \"%u:%02u:%02u\"@0x6f985bd8（FUN_6f7714c1 秒数 h/m/s）→ SetText([this+0x28c]=ScoreScreenElapsedTimeValue)")
    L.append("")
    L.append("== ⑤ 查名机制（E-0163 沿留「名→哈希计算位」收口）==")
    sp_ctor = get("e166d", "procedure_pseudo_code", "0x6f2a8a50")
    ss_ctor = get("e166d", "procedure_pseudo_code", "0x6f2a8440")
    A("FUN_6f09ef40" not in sp_ctor and "Ordinal_578" not in sp_ctor, "SP 构造体 FUN_6f2a8a50 零按名建帧")
    A("FUN_6f09ef40" not in ss_ctor and "Ordinal_578" not in ss_ctor, "SS 构造体 FUN_6f2a8440 零按名建帧")
    L.append("调用站形（三屏统一）: XOR EDX,EDX; MOV ECX,<名字串址>; CALL FUN_6f09ef40 ——名字走 ECX、纯查门=0")
    L.append("FUN_6f09ef40: PUSH ECX(存名)→FUN_6f09f000(0,&out)；命中取 [内层节点+0x18]=帧指针")
    L.append("FUN_6f09f000: ESI=EDX(粗键，槽55 恒 0)→外层桶(mask 0x6fbb9eac&键/桶表 0x6fbb9ea4，桶项 0xc)→节点首字段==粗键命中→FUN_6f0a01d0(节点+0x18, 名)")
    L.append("FUN_6f0a01d0=真查名层: Ordinal_590(名) 哈希→内层 TSHashTable(this=节点+0x18: +0x1c 桶/+0x24 掩码)→节点[0]==哈希 ∧ Ordinal_508(节点[5] 存名,名,0x7fffffff)==0")
    L.append("FUN_6f09fee0=裸插入（GetOrAdd+节点[0]=粗键）；FUN_6f09fa70=通用 GetOrAdd 核（虚调 (*this+4)）")
    L.append("勘误: E-0070/E-0124「顺序消费迭代器」已由 E-0163 勘误——本条补齐寄存器流与两层拓扑定案")
    L.append("")
    L.append("== ⑥ 生效档勘正（对仅读 war3.mpq 基档的语料面）==")
    L.append("三屏 FDF 生效档均=War3xLocal.mpq（E-0130 生效链 8>3>1>0；probe_e0042 read 仅 zlib 0x02，Local 档扇区 0x08=explode 需 E-0025 表区解压——")
    L.append("  基档 read 会误报 ABSENT）。SP 生效档 44 帧声明（基档 41，增 CustomCampaignButton 族）；SS 生效档 80（基档 73，增 TeamColorButton/")
    L.append("  TeamColorBackdrop/TabTextSelected 族）；MainMenu 生效档 84=基档 84 同数（字节不同 sha aad3950a… vs 基档 6142ee8f…，E-0124 语料树为基档版）。")
    L.append("  四名（CustomCampaignButton/ScoreScreenTeamColorButton/ScoreScreenTeamColorBackdrop/ScoreScreenTabTextSelected）在基档与联合 86 档语料零声明、")
    L.append("  两屏构造体（FUN_6f2a8a50/FUN_6f2a8440）零按名建帧——生效档是唯一帧来源，SP 槽55 大门（八字段全非空）在生效档下成立。")
    L.append("")
    L.append("== 断言 %d/%d %s ==" % (sum(1 for ok, _ in asserts if ok), len(asserts),
                                    "PASS" if all(ok for ok, _ in asserts) else "FAIL"))

    text_out = "\n".join(L)
    with open(out_txt, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text_out + "\n")
    print("asserts: %d/%d %s" % (sum(1 for ok, _ in asserts if ok), len(asserts),
                                 "PASS" if all(ok for ok, _ in asserts) else "FAIL"))
    for ok, label in asserts:
        if not ok:
            print("FAIL:", label)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
