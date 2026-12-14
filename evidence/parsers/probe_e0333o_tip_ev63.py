# probe_e0333o_tip_ev63.py -- HUD-TIP-EV（battle R345，2026-12-14）tip 提示域取证铺面零桥探针
# 纯静态 PE 直读＋capstation 站级普查＋MPQ 语料直读（对合 REA ev63-a/c/d 三 raw 30 调用）
# 面全录：RTTI 命名勘正／getter 薄壳与惰取孪生／离开面／触发面单 caller 双通道／
#         偏好 0x2a 缓存站／显帧互斥段零交涉／CCameraWar3 域普查勘误／TooltipBg ctor／
#         E8 全谱 caller 表／war3skins.txt ToolTip 语料映射
# 用法: python -I evidence/parsers/probe_e0333o_tip_ev63.py [--write | --check]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL_PATH = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
CORPUS_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
OUT_PATH = os.path.join(REPO, "evidence", "summaries", "e0333o-tip-ev63.txt")
DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

data = open(DLL_PATH, "rb").read()
actual_sha = hashlib.sha256(data).hexdigest()

pe_off = struct.unpack_from("<I", data, 0x3C)[0]
n_sec = struct.unpack_from("<H", data, pe_off + 6)[0]
opt_sz = struct.unpack_from("<H", data, pe_off + 20)[0]
img_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
sec_tbl = pe_off + 24 + opt_sz
SECS = []
for i in range(n_sec):
    s = sec_tbl + i * 40
    nm = data[s : s + 8].rstrip(b"\x00").decode("ascii", "replace")
    vsz, vaddr, rsz, rptr = struct.unpack_from("<4I", data, s + 8)
    SECS.append((nm, img_base + vaddr, vsz, rptr, rsz))


def va2off(va):
    for nm, sva, vsz, rptr, rsz in SECS:
        if sva <= va < sva + min(vsz, rsz):
            return rptr + (va - sva)
    return None


def rbytes(va, n):
    o = va2off(va)
    return None if o is None else data[o : o + n]


def ru32(va):
    b = rbytes(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


def rcstr(va, maxl=96):
    o = va2off(va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + maxl)
    if end < 0:
        end = o + maxl
    return data[o:end].decode("ascii", "replace")


def rtti_name(vt_va):
    col = ru32(vt_va - 4)
    if not col or va2off(col) is None:
        return None
    td = ru32(col + 12)
    if not td or va2off(td) is None:
        return None
    return rcstr(td + 8)


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True


def disasm_at(va, n):
    o = va2off(va)
    return list(md.disasm(data[o : o + n], va))


def e8_census(lo):
    """全 .text E8/E9 rel32 直连站普查（双通道通道二；E8 与 E9 双码扫描）"""
    hits = []
    for nm, sva, vsz, rptr, rsz in SECS:
        if "text" not in nm.lower() and "CODE" not in nm.upper():
            continue
        blob = data[rptr : rptr + rsz]
        for opcode in (b"\xe8", b"\xe9"):
            i = 0
            while True:
                i = blob.find(opcode, i)
                if i < 0:
                    break
                if i + 5 <= len(blob):
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    tgt = sva + i + 5 + rel
                    if tgt == lo:
                        hits.append(sva + i)
                i += 1
    return sorted(hits)


def e8_targets_in_body(lo, size):
    """体内直连 call 目标集（自函数起点顺序解码，无伪站）"""
    out = []
    for ins in disasm_at(lo, size):
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            out.append(int(ins.op_str, 16))
    return out


def body_zero_tipslot(lo, size):
    """体内 +0x1c8/+0x1cc/+0x1d0 引用站计数（capstone 逐指令，自函数起点解码）"""
    cnt = 0
    for ins in disasm_at(lo, size):
        for op in ins.operands:
            if op.type == capstone.x86.X86_OP_MEM and op.mem.disp in (0x1C8, 0x1CC, 0x1D0):
                cnt += 1
    return cnt


RESULTS = []


def check(label, cond, detail=""):
    RESULTS.append((bool(cond), label, detail))


# ---------------------------------------------------------------- S1 哈希门
check("S1.Game.dll sha256", actual_sha == DLL_SHA256, actual_sha)

# ---------------------------------------------------------------- S2 RTTI 命名勘正
name_uber = rtti_name(0x6F98F364)
name_tip = rtti_name(0x6F98F2E4)
name_unittip = rtti_name(0x6F9949A0)
check("S2.TD(vt 0x6f98f364)", name_uber == ".?AVCUberToolTipWar3@@", name_uber)
check("S2.TD(vt 0x6f98f2e4)", name_tip == ".?AVCToolTipWar3@@", name_tip)
check("S2.TD(CUnitTip 0x6f9949a0)", name_unittip == ".?AVCUnitTip@@", name_unittip)
check("S2.COL uber", ru32(0x6F98F364 - 4) == 0x6FA87A24, hex(ru32(0x6F98F364 - 4) or 0))
check("S2.COL tip", ru32(0x6F98F2E4 - 4) == 0x6FA879D4, hex(ru32(0x6F98F2E4 - 4) or 0))
check("S2.TD VA uber", ru32(0x6FA87A24 + 12) == 0x6FB8E288, hex(ru32(0x6FA87A24 + 12) or 0))
check("S2.TD VA tip", ru32(0x6FA879D4 + 12) == 0x6FB8E26C, hex(ru32(0x6FA879D4 + 12) or 0))

# ---------------------------------------------------------------- S3 getter 薄壳
shell_normal = rbytes(0x6F399720, 23)
check(
    "S3.FUN_6f399720 全 23B",
    shell_normal == bytes.fromhex("33d233c9e8775cfbff85c074078bc8e9ec60fbff33c0c3"),
    shell_normal.hex() if shell_normal else None,
)
shell_uber = rbytes(0x6F3997C0, 23)
check(
    "S3.FUN_6f3997c0 全 23B",
    shell_uber == bytes.fromhex("33d233c9e8d75bfbff85c074078bc8e9dc60fbff33c0c3"),
    shell_uber.hex() if shell_uber else None,
)
check("S3.shell 尾跳 normal", rbytes(0x6F39972F, 5) == bytes.fromhex("e9ec60fbff"))
check("S3.shell 尾跳 uber", rbytes(0x6F3997CF, 5) == bytes.fromhex("e9dc60fbff"))
check("S3.单例调用", rbytes(0x6F399724, 5) == bytes.fromhex("e8775cfbff"))

# ---------------------------------------------------------------- S4 FUN_6f34f820 普通 tip 惰取
check("S4.门站 cmp [esi+0x1c8],0", rbytes(0x6F34F848, 7) == bytes.fromhex("83bec801000000"))
check(
    "S4.alloc 链 (0,0x18ee,CGameUI.cpp,0x180)",
    rbytes(0x6F34F851, 17) == bytes.fromhex("6a0068ee18000068f8c4986f6880010000"),
)
check("S4.基构 FUN_6f384770 调站", rbytes(0x6F34F87E, 5) == bytes.fromhex("e8ed4e0300"))
check("S4.存站 [esi+0x1c8]", rbytes(0x6F34F887, 6) == bytes.fromhex("8986c8010000"))
check("S4.返读 [esi+0x1c8]", rbytes(0x6F34F88D, 6) == bytes.fromhex("8b86c8010000"))
tg_820 = e8_targets_in_body(0x6F34F820, 131)
check("S4.体 E8 目标集={alloc,基构}", tg_820 == [0x6F120628, 0x6F384770], str([hex(x) for x in tg_820]))
check("S4.体零锚站(无 FUN_6f0bd8a0)", 0x6F0BD8A0 not in tg_820)

# ---------------------------------------------------------------- S5 FUN_6f34f8b0 uber 惰取（对合 e0333 在档锚）
check("S5.门站 cmp [esi+0x1cc],0", rbytes(0x6F34F8D8, 7) == bytes.fromhex("83becc01000000"))
check("S5.存站 [esi+0x1cc]", rbytes(0x6F34F929, 6) == bytes.fromhex("8986cc010000"))
check("S5.y=0.1625f imm", rbytes(0x6F34F92F, 8) == bytes.fromhex("c74424046666263e"))
check("S5.锚 rel=[esi+0x428]", rbytes(0x6F34F940, 6) == bytes.fromhex("ffb628040000"))
check("S5.锚站 call FUN_6f0bd8a0", rbytes(0x6F34F948, 5) == bytes.fromhex("e853dfd6ff"))
check("S5.返读 [esi+0x1cc]", rbytes(0x6F34F94D, 6) == bytes.fromhex("8b86cc010000"))

# ---------------------------------------------------------------- S6 FUN_6f39a510 离开面
check("S6.簿记读 [esi+0x188]", rbytes(0x6F39A513, 6) == bytes.fromhex("8b8688010000"))
check("S6.call FUN_6f399720(类 1)", rbytes(0x6F39A522, 5) == bytes.fromhex("e8f9f1ffff"))
check("S6.call FUN_6f3997c0(类 2)", rbytes(0x6F39A52E, 5) == bytes.fromhex("e88df2ffff"))
check("S6.[tip+0x90]=0", rbytes(0x6F39A53B, 7) == bytes.fromhex("c7819000000000"))
check("S6.call [vt+0x64] 隐", rbytes(0x6F39A545, 3) == bytes.fromhex("ff5064"))
check("S6.簿记清 [esi+0x188]=0", rbytes(0x6F39A548, 10) == bytes.fromhex("c7868801000000000000"))

# ---------------------------------------------------------------- S7 FUN_6f3b5010 门臂
check("S7.cmp [esi+0x1b4]", rbytes(0x6F3B502B, 7) == bytes.fromhex("83beb401000000"))
check("S7.cmp [eax+0x1d0]", rbytes(0x6F3B5038, 7) == bytes.fromhex("83b8d001000000"))
check("S7.uber getter 调站", rbytes(0x6F3B5047, 5) == bytes.fromhex("e87447feff"))
check("S7.tip vt+0x74 调站", rbytes(0x6F3B506D, 3) == bytes.fromhex("ff5274"))
check("S7.包装 FUN_6f3aec00 调站", rbytes(0x6F3B50A4, 5) == bytes.fromhex("e8579bffff"))

# ---------------------------------------------------------------- S8 偏好 0x2a 缓存站
check("S8.[edi+0x1d0]=eax 站", rbytes(0x6F34B712, 6) == bytes.fromhex("8987d0010000"))
check("S8.FUN_6f023e00 调站", rbytes(0x6F34B6F3, 5) == bytes.fromhex("e80887cdff"))
check("S8.FUN_6f023ed0 调站(键 0x2a)", rbytes(0x6F34B705, 5) == bytes.fromhex("e8c687cdff"))
check("S8.键 0x2a push", rbytes(0x6F34B701, 2) == bytes.fromhex("6a2a"))
check("S8.[edi+0x1d4]=eax 站(键 0x3f)", rbytes(0x6F34B72E, 6) == bytes.fromhex("8987d4010000"))
check("S8.宿主=CGameUI ctor 体界", 0x6F349FA0 <= 0x6F34B712 < 0x6F34B787, "REA ev63-d resolve")

# ---------------------------------------------------------------- S9 显帧互斥段零交涉
check("S9.FUN_6f356ac0 体零 tip 槽(298B)", body_zero_tipslot(0x6F356AC0, 298) == 0)
check("S9.FUN_6f391780 体零 tip 槽(136B)", body_zero_tipslot(0x6F391780, 136) == 0)
check("S9.FUN_6f392060 体零 tip 槽(214B)", body_zero_tipslot(0x6F392060, 214) == 0)
check("S9.FUN_6f391780 静态 0x6f95cd48", rbytes(0x6F3917C7, 7) == bytes.fromhex("c745e048cd956f"))
check("S9.FUN_6f391780 vt+0xc 调站", rbytes(0x6F3917EB, 3) == bytes.fromhex("ff500c"))
tg_1780 = e8_targets_in_body(0x6F391780, 136)
check("S9.FUN_6f391780 E8={FUN_6f0b9570}", tg_1780 == [0x6F0B9570], str([hex(x) for x in tg_1780]))
tg_356 = e8_targets_in_body(0x6F356AC0, 298)
check(
    "S9.FUN_6f356ac0 E8 目标集",
    tg_356
    == [
        0x6F09CCA0,
        0x6F392200,
        0x6F34CD50,
        0x6F342EF0,
        0x6F346A60,
        0x6F392060,
        0x6F391780,
        0x6F392200,
        0x6F356E50,
    ],
    str([hex(x) for x in tg_356]),
)
# FUN_6f392060 [this+0x1dc] 写站存在性（capstone 扫描）
q1dc = []
for ins in disasm_at(0x6F392060, 214):
    if ins.mnemonic == "mov" and "0x1dc" in ins.op_str:
        q1dc.append((hex(ins.address), ins.op_str))
check("S9.FUN_6f392060 [this+0x1dc] 写站", len(q1dc) == 1, str(q1dc))

# ---------------------------------------------------------------- S10 CCameraWar3 域普查勘误
check("S10.TD(0x6f98b37c)", rtti_name(0x6F98B37C) == ".?AVCCameraWar3@@", rtti_name(0x6F98B37C))
check("S10.TD(0x6f950bd0)", rtti_name(0x6F950BD0) == ".?AVCAgent@@", rtti_name(0x6F950BD0))
check("S10.TD(0x6f95214c)", rtti_name(0x6F95214C) == ".?AVTRefCnt@@", rtti_name(0x6F95214C))
check("S10.TD(0x6f96fd60)", rtti_name(0x6F96FD60) == ".?AVFloat@@", rtti_name(0x6F96FD60))
check(
    "S10.CCameraWar3 ctor +0x1d0=CFloat vt 站",
    rbytes(0x6F34029D, 10) == bytes.fromhex("c787d001000060fd966f"),
)
check(
    "S10.CCameraWar3 析构段尾 vt 回 CAgent",
    rbytes(0x6F340C02, 6) == bytes.fromhex("c706d00b956f"),
)
sentinels = []
import re as _re

for ins in disasm_at(0x6F340990, 677):
    if ins.mnemonic == "mov" and ins.op_str.endswith("0x6f95214c"):
        m = _re.search(r"\+ (0x[0-9a-f]+)\]", ins.op_str)
        if m:
            sentinels.append(m.group(1))
check("S10.TRefCnt 哨兵槽恰 14", len(sentinels) == 14, str(sentinels))
check(
    "S10.哨兵槽集",
    sorted(sentinels)
    == sorted(
        [
            "0x4ac",
            "0x468",
            "0x1d0",
            "0x1b4",
            "0x1a4",
            "0x18c",
            "0x174",
            "0x15c",
            "0x144",
            "0x12c",
            "0x114",
            "0xfc",
            "0xe4",
            "0xcc",
        ]
    ),
)

# ---------------------------------------------------------------- S11 FUN_6f0c30a0 TooltipBg ctor
check("S11.体界 257B", len(disasm_at(0x6F0C30A0, 257)) > 0)
has_bg = False
slot_final = {}
for ins in disasm_at(0x6F0C30A0, 257):
    if "0x3ccccccd" in ins.op_str:
        has_bg = True
    if ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr ["):
        m = _re.search(r"\[e.. \+ (0x[0-9a-f]+)\], (0x[0-9a-f]+)$", ins.op_str)
        if m:
            slot_final[m.group(1)] = int(m.group(2), 16)  # 后写覆盖前写＝终值
check("S11.+0x38 缺省 0x3ccccccd(0.025f)", has_bg)
check("S11.sstr1 lea esi,[edi+0x14]", rbytes(0x6F0C30CC, 3) == bytes.fromhex("8d7714"))
check("S11.sstr2 lea esi,[edi+0x20]", rbytes(0x6F0C3122, 3) == bytes.fromhex("8d7720"))
check("S11.RCString vt 写(×2)", rbytes(0x6F0C30FB, 6) == bytes.fromhex("c7067c2f956f") and rbytes(0x6F0C3136, 6) == bytes.fromhex("c7067c2f956f"))
check(
    "S11.RCStaticString vt 终值写(×2)",
    rbytes(0x6F0C311C, 6) == bytes.fromhex("c706c466956f") and rbytes(0x6F0C3150, 6) == bytes.fromhex("c706c466956f"),
)
check(
    "S11.RCString/RCStaticString TD 名",
    rtti_name(0x6F952F7C) == ".?AVRCString@@"
    and rtti_name(0x6F9566C4) == ".?AVRCStaticString@@",
    "%s/%s" % (rtti_name(0x6F952F7C), rtti_name(0x6F9566C4)),
)

# ---------------------------------------------------------------- S12 E8 全谱 caller 表（双通道）
e8_map = {
    0x6F39A510: [0x6F3A290B],
    0x6F3B5010: [0x6F3A2284],
    0x6F3A7400: [0x6F3A083D],
    0x6F3A07D0: [],
    0x6F399720: [0x6F39A522, 0x6F3AC7B4, 0x6F3B50FE],
    0x6F3997C0: [0x6F39A52E, 0x6F3AC824, 0x6F3B5047],
    0x6F391780: [0x6F35444E, 0x6F356BAC, 0x6F357938],
    0x6F392060: [
        0x6F34AE99,
        0x6F3518D1,
        0x6F352163,
        0x6F3524B7,
        0x6F3566EE,
        0x6F356BA1,
        0x6F37F75C,
        0x6F39FC4E,
    ],
}
for tgt, expect in e8_map.items():
    got = e8_census(tgt)
    check("S12.E8 %08x 恰 %d 站" % (tgt, len(expect)), got == sorted(expect), str([hex(x) for x in got]))

# FUN_6f34f820/34f8b0 站数（14/21）
got_820 = e8_census(0x6F34F820)
got_8b0 = e8_census(0x6F34F8B0)
check("S12.E8 FUN_6f34f820 恰 14 站", len(got_820) == 14, str([hex(x) for x in got_820]))
check("S12.E8 FUN_6f34f8b0 恰 21 站", len(got_8b0) == 21, str([hex(x) for x in got_8b0]))
check(
    "S12.FUN_6f399720 恰 3 站（e0333:300 对拍）",
    sorted(e8_census(0x6F399720)) == [0x6F39A522, 0x6F3AC7B4, 0x6F3B50FE],
)
check(
    "S12.FUN_6f3997c0 恰 3 站（e0333:300 对拍）",
    sorted(e8_census(0x6F3997C0)) == [0x6F39A52E, 0x6F3AC824, 0x6F3B5047],
)

# ---------------------------------------------------------------- S13 war3skins.txt 语料映射
import re

EXPECTED_DEFAULT = {
    "OccupBackdrop": "UI\\Widgets\\Console\\Human\\infocard-heroattributes-int.blp",
    "OccupBackground": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp",
    "OccupBorder": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp",
    "ToolTipBackground": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp",
    "ToolTipBorder": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp",
    "ToolTipGoldIcon": "UI\\Widgets\\ToolTips\\Human\\ToolTipGoldIcon.blp",
    "ToolTipLumberIcon": "UI\\Widgets\\ToolTips\\Human\\ToolTipLumberIcon.blp",
    "ToolTipStonesIcon": "UI\\Widgets\\ToolTips\\Human\\ToolTipStonesIcon.blp",
    "ToolTipManaIcon": "UI\\Widgets\\ToolTips\\Human\\ToolTipManaIcon.blp",
    "ToolTipSupplyIcon": "UI\\Widgets\\ToolTips\\Human\\ToolTipSupplyIcon.blp",
    "UnitTipBackground": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background2.blp",
}


def skins_tooltip_map(mpq_name):
    arc = Mpq(os.path.join(CORPUS_DIR, mpq_name))
    blob = arc.read("UI\\war3skins.txt")
    txt = blob.decode("utf-8", "replace")
    sec = None
    out = {}
    for ln in txt.splitlines():
        s = ln.strip()
        m = re.match(r"^\[([^\]]+)\]", s)
        if m:
            sec = m.group(1)
            continue
        if sec == "Default" and re.match(r"^(ToolTip|Occup|UnitTip)\w*=", s):
            k, v = s.split("=", 1)
            out[k] = v
    return len(txt.splitlines()), out


n_lines_patch, map_patch = skins_tooltip_map("War3Patch.mpq")
check("S13.War3Patch war3skins.txt 720 行", n_lines_patch == 720, str(n_lines_patch))
check("S13.[Default] ToolTip 键恰 11", len(map_patch) == 11, str(sorted(map_patch)))
check("S13.[Default] 键值全表", map_patch == EXPECTED_DEFAULT)
arc_w3 = Mpq(os.path.join(CORPUS_DIR, "war3.mpq"))
blob_w3 = arc_w3.read("UI\\war3skins.txt")
txt_w3 = blob_w3.decode("utf-8", "replace")
sec_w3 = None
keys_w3 = set()
for ln in txt_w3.splitlines():
    s = ln.strip()
    m = re.match(r"^\[([^\]]+)\]", s)
    if m:
        sec_w3 = m.group(1)
        continue
    if sec_w3 == "Default" and re.match(r"^ToolTip\w*=", s):
        keys_w3.add(s.split("=", 1)[0])
check(
    "S13.war3.mpq [Default] ToolTip 键集(旧版 7 键)",
    keys_w3
    == {
        "ToolTipBackground",
        "ToolTipBorder",
        "ToolTipGoldIcon",
        "ToolTipLumberIcon",
        "ToolTipManaIcon",
        "ToolTipStonesIcon",
        "ToolTipSupplyIcon",
    },
    str(sorted(keys_w3)),
)

# ---------------------------------------------------------------- 输出
lines = []
lines.append("probe_e0333o_tip_ev63 -- HUD-TIP-EV（battle R345，2026-12-14）tip 提示域零桥探针")
lines.append("DLL sha256 = %s" % actual_sha)
lines.append("检查总数 = %d" % len(RESULTS))
npass = sum(1 for ok, _, _ in RESULTS if ok)
lines.append("PASS = %d  FAIL = %d" % (npass, len(RESULTS) - npass))
lines.append("")
for ok, label, detail in RESULTS:
    tag = "[PASS]" if ok else "[FAIL]"
    if detail:
        lines.append("%s %s  (%s)" % (tag, label, detail))
    else:
        lines.append("%s %s" % (tag, label))
lines.append("")
lines.append("REA 对合：ev63-a-tip-faces（16 调用）/ ev63-c-resolve-stations（8）/ ev63-d-tip-trigger-hosts（6）")
lines.append("raw：out-20261214125440-ev63-c-resolve-stations-dmkd.json")
lines.append("      out-20261214125445-ev63-a-tip-faces-r98u.json")
lines.append("      out-20261214125801-ev63-d-tip-trigger-hosts-p4lv.json")
text = "\n".join(lines) + "\n"

if "--write" in sys.argv:
    with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("written", OUT_PATH)
elif "--check" in sys.argv:
    with open(OUT_PATH, "r", encoding="utf-8", newline="") as f:
        prev = f.read()
    same = prev == text
    print("check:", "SAME" if same else "MISMATCH")
    sys.exit(0 if same else 1)
else:
    print(text)
