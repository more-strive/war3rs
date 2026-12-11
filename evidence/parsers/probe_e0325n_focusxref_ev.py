# probe_e0325n_focusxref_ev.py v1 -- 菜单线纯取证（MENU-EV18，E-0325 增补十二，2026-12-11）：
#   清账 MENU-EV17（R187 增补十一）沿留六项（零桥 capstone＋byte-scan＋全域普查；零 REA job；零 War3.exe；
#   零运行期探针；零视觉判读；零 crates/ 触碰）：
#   ①slot52/53/d3a0/6f099610 直接 caller 全谱逐宿主定性——E8+E9 双码＋全节 dword＋非对齐立即数普查：
#     slot52=FUN_6f09a320 直接 E8 恰 1 站（0x6f2888aa∈FUN_6f288840，CGlueToolTipWar3.cpp 单元）＋E9 尾跳
#     恰 1 站（0x6f0a345f∈FUN_6f0a3430=文本族槽52覆写体）；slot53=FUN_6f09d450 E8=0＋E9 恰 1（0x6f0a3bd2
#     ∈FUN_6f0a3ba0 同族覆写体）；FUN_6f09d3a0（显式 bit1 setter）E8/E9/dword 全零＝无消费站死体（登记面）；
#     FUN_6f099610 E8 恰 3＝自递归＋slot52/slot53 体内站；其余消费全走 vtable（slot52/53 各恰 85 引用）。
#   ②alloc 第三/四参 Storm 侧签名语义——0x6f120628=FF25→IAT 0x6f94e678→Storm.dll 序号 #401（E-0053 对合）；
#     Storm.dll sha256 f8f519cf…63eb、ord_base=101、#401=0x1502b830：签名 (size, tag, line, flags)＝
#     (tag 首 dword+line) 哈希→&0xff 选桶（桶记录 24B @0x15055770，桶临界区），size≤0x7fffffff 门，
#     flags bit26/27 分支测试；Game.dll 全域普查 2615 站：p4 解码域恰 {0:753, 8:120}；p3 负哨兵 123 站＝-2×107/-1×16；
#     非负域 9..8692＝源行号。
#   ③FUN_6f095cb0 体逐句——EV17「1334B」＝extent_of 4-CC 合并界勘正（四函数 318+877+80+54 连并）：真体
#     [0x6f095cb0,0x6f095ded) 317B ret 4（条件子帧实例化步进体）；FUN_6f095df0 877B（0xc4B 简单帧属性施加器）；
#     FUN_6f096160 79B（apply 型处理器派发体 [0x6f95a4b8+idx*4]）；FUN_6f0961b0 54B；call inventory 40 站重切
#     ＝6+29+4+1。
#   ④BN 四类 slot55 逐屏 [esi/edi+off] 字段边表——CBattleNetChatPanel 0x2e4→0x2ec→0x348→0x34c／
#     CBattleNetClanInviteDialog 0x1e4→0x1f8→0x214／CBattleNetCustomJoinPanel 双链 0x240→0x208→0x204＋
#     0x1e0→0x1e4→0x1f0／CBattleNetStandardPanel 0x250→0x240→0x24c。
#   ⑤0x6f975d40/0x6f9922fc vtable RTTI＝CGlueButtonWar3／CPortraitButton（slot66=0x6f0aadd0 与 CButtonFrame
#     同值；对 0x6f95b318 覆写槽集 7/10）。
#   ⑥域B bit9↔+0x18c 位级映射闭环——名表 0x6f959b28（11 项×0xC={名串,旗标位,类位号}）：
#     AUTODOWN→0x200（类位3）／AUTOTRACK 0x1·CLICKONMOUSEDOWN 0x2·RELEASENOTIFY 0x4·DRAG 0x8·
#     HIGHLIGHTONFOCUS 0x10·HIGHLIGHTONMOUSEOVER 0x40（类位1）／HIGHLIGHT 0x100·SHIFTDESELECT 0x200（类位15）／
#     EXCLUSIVE 0x200·ATLEASTONE 0x400（类位14）；解析向 FUN_6f0804b0（分隔 " |"@0x6f956d8c，Storm!#504 拷贝
#     0x6f12068e＋#508 比对 0x6f12070c，E-0255 ControlStyle 0x146→def+0x18c）；序列化向 FUN_6f080600
#     （flags∧(kind&(1<<类位)) 过滤，"|"@0x6f956d90 连接）；装配步 FUN_6f093e40（PTR_LAB 0x6f95a4a0 槽14）＝
#     test [ebx+0x18c],0x200/0x400→be300/bf320(edi) 域B 置/清；slot66 外态（EV17 事实㊷ C12/C13）＝按下回落
#     0x66 Up（AUTODOWN 置位时）／0x67 Down（清位时）＝全链闭环。
# 用法：
#   python -I evidence/parsers/probe_e0325n_focusxref_ev.py <Game.dll> <Storm.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325n-focusxref-ev.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
from probe_e0325j_refocus_defocus_ev import host_of, ops_at, rtti_name  # noqa: E402
from probe_e0325l_tabring_ev import body_calls, e8_callers, int3_end, seq  # noqa: E402
from probe_e0325m_focusres_ev import data_refs, extent_of, slot_of  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_DLL_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
SUM_M_SHA256 = "8b23db2f7726997bec99fa66f333df6fa7a21167ebd4daf72919ea73e4a90e54"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325n-focusxref-ev.txt"))
storm_raw = b""  # main 装载（全局只读面）

# ---------------------------------------------------------------- ①钉值
SLOT52 = 0x6F09A320
SLOT53 = 0x6F09D450
BIT1_SETTER = 0x6F09D3A0
REWRITER = 0x6F099610
EXT_4 = {SLOT52: 0x6F09A369, SLOT53: 0x6F09D496, BIT1_SETTER: 0x6F09D3BB, REWRITER: 0x6F099697}
OVR52 = 0x6F0A3430
OVR53 = 0x6F0A3BA0
TOOLTIP_HOST = 0x6F288840
TOOLTIP_CALLER = 0x6F29F460
TOOLTIP_TAG = 0x6F978320

# ---------------------------------------------------------------- ④钉值（边=(ecx 前帧域, push 后帧域)）
BN_EDGES = {
    ("CBattleNetChatPanel", 0x6F97E340, 0x6F2B7560):
        [(0x6F2B8519, 0x2E4, 0x2EC), (0x6F2B852A, 0x2EC, 0x348), (0x6F2B853B, 0x348, 0x34C)],
    ("CBattleNetClanInviteDialog", 0x6F97DC60, 0x6F2B8690):
        [(0x6F2B914F, 0x1E4, 0x1F8), (0x6F2B9160, 0x1F8, 0x214)],
    ("CBattleNetCustomJoinPanel", 0x6F98023C, 0x6F2B92C0):
        [(0x6F2B9647, 0x240, 0x208), (0x6F2B9658, 0x208, 0x204),
         (0x6F2B983A, 0x1E0, 0x1E4), (0x6F2B984B, 0x1E4, 0x1F0)],
    ("CBattleNetStandardPanel", 0x6F981AD8, 0x6F2BB770):
        [(0x6F2BBA8A, 0x250, 0x240), (0x6F2BBA9B, 0x240, 0x24C)],
}

# ---------------------------------------------------------------- ⑤钉值
VT_NEW = ((0x6F975D40, "CGlueButtonWar3"), (0x6F9922FC, "CPortraitButton"))
VT_CBF = 0x6F95B318
VT_DIFF_975D40 = [(1, "0x6f28ab60"), (10, "0x6f297d80"), (34, "0x6f297190"),
                  (35, "0x6f2973c0"), (59, "0x6f296000"), (68, "0x6fa7e960"), (71, "0x6f28a304")]
VT_DIFF_9922FC = [(1, "0x6f38add0"), (3, "0x6f3a0420"), (11, "0x6f3a4900"), (12, "0x6f3a4020"),
                  (27, "0x6f3a2bb0"), (46, "0x6f3a2c80"), (68, "0x6f3bd260"),
                  (69, "0x6f3b9170"), (70, "0x6f3b9970"), (71, "0x6f3be560")]

# ---------------------------------------------------------------- ⑥钉值
STYLE_TABLE = 0x6F959B28
STYLE_ROWS = [
    (0x6F959BAC, "AUTODOWN", 0x200, 3),
    (0x6F959BB8, "AUTOTRACK", 0x1, 2),
    (0x6F959BC4, "CLICKONMOUSEDOWN", 0x2, 2),
    (0x6F959BD8, "RELEASENOTIFY", 0x4, 2),
    (0x6F959BE8, "DRAG", 0x8, 2),
    (0x6F959BF0, "HIGHLIGHTONFOCUS", 0x10, 2),
    (0x6F959C04, "HIGHLIGHTONMOUSEOVER", 0x40, 2),
    (0x6F957DAC, "HIGHLIGHT", 0x100, 15),
    (0x6F959C1C, "SHIFTDESELECT", 0x200, 15),
    (0x6F959C2C, "EXCLUSIVE", 0x200, 14),
    (0x6F959C38, "ATLEASTONE", 0x400, 14),
]
PARSE_HANDLER = 0x6F0804B0
PARSE_CLONE_A = 0x6F080400
PARSE_CLONE_B = 0x6F080550
SERIALIZER = 0x6F080600
TRANSFER = 0x6F093E40
PTR_LAB = 0x6F95A4A0

# ---------------------------------------------------------------- 通用小工具
def rel_callers(pe, target, opcode):
    """E8/E9 双码直接站（零桥普查先例：caller 普查 E8+E9 双码）。"""
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        for k in range(len(blob) - 5):
            if blob[k] == opcode:
                rel = struct.unpack_from("<i", blob, k + 1)[0]
                site = pe.base + vaddr + k
                if site + 5 + rel == target:
                    out.append(site)
    return out


def dword_refs_all(pe, target):
    """全节 4 对齐 dword==target（含 .text 表引用）。"""
    out = []
    pat = struct.pack("<I", target)
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            if k % 4 == 0:
                out.append((name, pe.base + vaddr + k))
            pos = k + 1
    return out


def imm32_text_unaligned(pe, target):
    """.text 内非对齐 dword==target（mov reg,imm32 立即数取址形态）。"""
    pat = struct.pack("<I", target)
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            if k % 4:
                out.append(pe.base + vaddr + k)
            pos = k + 1
    return out


def ins_window_back(pe, dis, site, span=0x40):
    """前向解 [site-span, site]，取恰达 site 的流（站窗对齐解码）。"""
    for back in range(span, 6, -2):
        lo = site - back
        try:
            ins = list(dis.md.disasm(pe.read(lo, back + 5), lo))
        except Exception:
            continue
        if ins and ins[-1].address == site:
            return ins
    return None


def ret_end(pe, dis, start, maxlen=0x800):
    """线性解至首个 int3 的近似真体界；内部 jmp 不停（体尾=int3 前一条 ret/jmp）。"""
    prev = None
    for i in seq(dis, start, start + maxlen):
        if i.mnemonic == "int3":
            if prev is not None and prev.mnemonic in ("ret", "jmp"):
                return prev.address + prev.size
            return i.address
        prev = i
    return None


def arg4_backward(pe, dis, site):
    """call 站反向连续 push imm32×4，返回 (p1,p2,p3,p4)（cdecl push 反序）。"""
    ins = ins_window_back(pe, dis, site)
    if not ins:
        return None
    pushes = []
    for i in reversed(ins[:-1]):
        if i.mnemonic == "push":
            try:
                pushes.append(int(i.op_str, 16))
            except ValueError:
                return None
        elif i.mnemonic in ("call", "ret", "jmp"):
            break
        if len(pushes) >= 4:
            break
    if len(pushes) < 4:
        return None
    return pushes[0], pushes[1], pushes[2], pushes[3]  # (p1 尺寸, p2 tag, p3 line, p4 flags)


# ---------------------------------------------------------------- 基准门
def section_gate(rep, pe, dis, dll_path, storm_path):
    rep.head("\n== 0. 基准门（双件哈希＋段面＋前档摘要锚）")
    sha = hashlib.sha256(pe.raw).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "G1 Game.dll sha256 全钉", sha)
    rep.check(pe.base == 0x6F000000, "G2 Game.dll image base 0x6f000000", hex(pe.base))
    tsec = [s for s in pe.secs if s[0] == ".text"][0]
    rep.check(tsec[1] == 0x1000 and tsec[4] == 0x94D000, "G3 .text 原始段界", "%08x/%08x" % (tsec[1], tsec[4]))
    ssha = hashlib.sha256(storm_raw).hexdigest()
    rep.check(ssha == STORM_DLL_SHA256, "G4 Storm.dll sha256 全钉（新增分析件）", ssha)
    sum_path = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325m-focusres-ev.txt"))
    try:
        raw = open(sum_path, "rb").read()
        h = hashlib.sha256(raw.replace(b"\r\n", b"\n")).hexdigest()
        rep.check(h == SUM_M_SHA256, "G5 e0325m 摘要 LF 归一 sha256 复核", h)
    except OSError:
        rep.check(False, "G5 e0325m 摘要存在", "missing")


# ---------------------------------------------------------------- ① caller 全谱
def section_callers(rep, pe, dis):
    rep.head("\n## A. ①slot52/53/d3a0/6f099610 直接 caller 全谱（E8+E9 双码＋全节 dword＋非对齐 imm）")
    e8_52 = e8_callers(pe, SLOT52)
    e9_52 = rel_callers(pe, SLOT52, 0xE9)
    rep.check(e8_52 == [0x6F2888AA], "A1 slot52 直接 E8 恰 1 站", str([hex(s) for s in e8_52]))
    rep.check(e9_52 == [0x6F0A345F], "A2 slot52 E9 尾跳恰 1 站（∈6f0a3430 覆写体）", str([hex(s) for s in e9_52]))
    refs52 = dword_refs_all(pe, SLOT52)
    slots52 = [slot_of(pe, a)[1] for _n, a in refs52]
    rep.check(len(refs52) == 85 and set(slots52) == {52},
              "A3 slot52 .rdata 引用恰 85 全落槽52（虚分派主导）", "%d/%s" % (len(refs52), sorted(set(slots52))))
    e8_53 = e8_callers(pe, SLOT53)
    e9_53 = rel_callers(pe, SLOT53, 0xE9)
    rep.check(e8_53 == [], "A4 slot53 直接 E8＝0", "")
    rep.check(e9_53 == [0x6F0A3BD2], "A5 slot53 E9 尾跳恰 1 站（∈6f0a3ba0 覆写体）", str([hex(s) for s in e9_53]))
    refs53 = dword_refs_all(pe, SLOT53)
    slots53 = [slot_of(pe, a)[1] for _n, a in refs53]
    rep.check(len(refs53) == 85 and set(slots53) == {53},
              "A6 slot53 .rdata 引用恰 85 全落槽53", "%d/%s" % (len(refs53), sorted(set(slots53))))
    rep.check(e8_callers(pe, BIT1_SETTER) == [] and rel_callers(pe, BIT1_SETTER, 0xE9) == []
              and dword_refs_all(pe, BIT1_SETTER) == [] and imm32_text_unaligned(pe, BIT1_SETTER) == [],
              "A7 FUN_6f09d3a0＝零消费站（E8/E9/dword/非对齐 imm 全零）＝死体登记面", "")
    e8_rw = e8_callers(pe, REWRITER)
    rep.check(e8_rw == [0x6F099684, 0x6F09A352, 0x6F09D487],
              "A8 FUN_6f099610 直接 E8 恰 3（自递归+slot52 体内+slot53 体内）", str([hex(s) for s in e8_rw]))
    rep.check(rel_callers(pe, REWRITER, 0xE9) == [] and dword_refs_all(pe, REWRITER) == []
              and imm32_text_unaligned(pe, REWRITER) == [],
              "A9 FUN_6f099610＝纯内部帮助体（E9/dword/imm 全零）", "")
    ins = ops_at(dis, 0x6F09A352, 1)
    rep.check(ins == [("call", "0x6f099610")] and 0x6F09A320 <= 0x6F09A352 < EXT_4[SLOT52],
              "A10 站 0x6f09a352∈slot52 体 [0x6f09a320,0x6f09a369)", str(ins))
    ins = ops_at(dis, 0x6F09D487, 1)
    rep.check(ins == [("call", "0x6f099610")] and 0x6F09D450 <= 0x6F09D487 < EXT_4[SLOT53],
              "A11 站 0x6f09d487∈slot53 体 [0x6f09d450,0x6f09d496)", str(ins))
    for fn, tag, edx, tail in ((OVR52, "slot52 覆写", "0", SLOT52), (OVR53, "slot53 覆写", "1", SLOT53)):
        end = int3_end(pe, fn)
        ops = [(i.mnemonic, i.op_str) for i in seq(dis, fn, end)]
        calls = [o for o in ops if o[0] == "call"]
        tail_ops = [o for o in ops if o[0] == "jmp"]
        rep.check(calls == [("call", "0x6f185450")] and tail_ops == [("jmp", hex(tail))],
                  "A12 %s FUN_%08x＝逐渲染记录 6f185450(edx=%s)+尾跳基类（零 E8 caller）"
                  % (tag, fn, edx), "extent %s" % hex(end))
        edx_site = 0x6F0A344C if fn == OVR52 else 0x6F0A3BBC
        edx_ops = [("xor", "edx, edx")] if fn == OVR52 else [("mov", "edx, 1")]
        ins = ops_at(dis, edx_site, 1)
        rep.check(ins == edx_ops, "A12b 覆写体记录 edx 站 %08x" % edx_site, str(ins))
    end = int3_end(pe, TOOLTIP_HOST)
    calls = [(i.address, i.op_str) for i in seq(dis, TOOLTIP_HOST, end) if i.mnemonic == "call"]
    rep.check(end == 0x6F28895C and calls == [(0x6F288876, "0x6f0a0b80"), (0x6F2888AA, "0x6f09a320"),
              (0x6F2888BD, "0x6f120628"), (0x6F2888D7, "0x6f0a4700"), (0x6F2888F3, "0x6f0bd750"),
              (0x6F288911, "0x6f0a62a0")],
              "A13 slot52 唯一直接 caller 宿主 FUN_6f288840＝284B（SEH；6 直调含 slot52/alloc）",
              "extent %s" % hex(end))
    rep.check(e8_callers(pe, TOOLTIP_HOST) == [0x6F29F4CC]
              and host_of(pe, dis, 0x6F29F4CC) == TOOLTIP_CALLER,
              "A14 FUN_6f288840 唯一 caller＝0x6f29f4cc∈FUN_6f29f460", "")
    a1 = arg4_backward(pe, dis, 0x6F2888BD)
    a2 = arg4_backward(pe, dis, 0x6F29F4B3)
    tag = None
    try:
        tag = pe.cstr(TOOLTIP_TAG, 96)
    except Exception:
        pass
    rep.check(a1 == (0x1DC, TOOLTIP_TAG, 0x28, 0) and a2 == (0x17C, TOOLTIP_TAG, 0x4C, 0),
              "A15 两宿主 alloc＝(0x1dc/0x17c, 同 tag, 0x28/0x4c, 0)", "%s / %s" % (a1, a2))
    rep.check(tag == "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CGlueToolTipWar3.cpp",
              "A16 tag 串＝CGlueToolTipWar3.cpp 全路径（两宿主 alloc-tag 单元归 CGlueToolTipWar3）", repr(tag))
    end = int3_end(pe, TOOLTIP_CALLER)
    calls = [i.op_str for i in seq(dis, TOOLTIP_CALLER, end) if i.mnemonic == "call"]
    rep.check(end == 0x6F29F552 and calls == ["0x6f2c0920", "0x6f120628", "0x6f288840",
              "dword ptr [eax]", "0x6f0aa130", "dword ptr [eax + 0xe4]", "dword ptr [eax + 0xd4]"],
              "A17 FUN_6f29f460＝242B（全局查询→alloc→6f288840→SetText→+0xe4→slot53 显）",
              "extent %s calls %s" % (hex(end), calls))


# ---------------------------------------------------------------- ② Storm!#401 alloc
STUBS = [(0x6F120628, 0x6F94E678, 401), (0x6F1205CE, 0x6F94E5C8, 403),
         (0x6F1205D4, 0x6F94E5C4, 578), (0x6F120688, 0x6F94E6B8, 507),
         (0x6F12068E, 0x6F94E6BC, 504), (0x6F12070C, 0x6F94E70C, 508),
         (0x6F12063A, 0x6F94E684, 503)]


def section_alloc(rep, pe, dis, spe, sdis, storm_raw):
    rep.head("\n## B. ②alloc 第三/四参 Storm 侧签名语义（FUN_6f120628→Storm!#401）")
    ok = True
    details = []
    for stub, iat, ordinal in STUBS:
        b = pe.read(stub, 6)
        got = struct.unpack_from("<I", b, 2)[0] if b[0] == 0xFF and b[1] == 0x25 else None
        if got != iat:
            ok = False
        details.append("%08x→%08x" % (stub, iat))
    rep.check(ok, "B1 FF25 导入桩 7 件 disp32=IAT 槽（E-0053 fact⑧ 同形）", " ".join(details))
    e0 = struct.unpack_from("<I", pe.raw, 0x3C)[0] + 24
    imp_rva = struct.unpack_from("<I", pe.raw, e0 + 104)[0]
    imp_o = pe.off(pe.base + imp_rva)
    want = {}
    for _stub, iat, _o in STUBS:
        want[iat] = True
    found = {}
    idx = 0
    while True:
        o = imp_o + idx * 20
        oft, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", pe.raw, o)
        if oft == 0 and ft == 0:
            break
        dll = pe.cstr(pe.base + name_rva, 64)
        ti = pe.off(pe.base + ft)
        n = 0
        while True:
            v = struct.unpack_from("<I", pe.raw, ti + n * 4)[0]
            if v == 0:
                break
            slot = pe.base + ft + n * 4
            if slot in want:
                found[slot] = (dll, v & 0x7FFFFFFF, bool(v & 0x80000000))
            n += 1
        idx += 1
    ok = all(found.get(iat) == ("Storm.dll", ordinal, True) for _s, iat, ordinal in STUBS)
    rep.check(ok, "B2 导入表 7 槽全=Storm.dll 按序号导入（#578/#403/#401/#507/#504/#508/#503）",
              " ".join("%08x=#%d" % (iat, found[iat][1]) for _s, iat, _o in STUBS))
    sopt = struct.unpack_from("<I", storm_raw, 0x3C)[0] + 24
    exp_rva = struct.unpack_from("<I", storm_raw, sopt + 96)[0]
    eo = spe.off(spe.base + exp_rva)
    name_rva, ord_base, nfuncs, nnames, addrfuncs = struct.unpack_from("<IIIII", storm_raw, eo + 12)
    rep.check(spe.cstr(spe.base + name_rva, 32) == "Storm.dll" and ord_base == 101 and nfuncs == 814,
              "B3 Storm 导出目录＝ord_base 101/nfuncs 814", "%s/%d/%d" % (
                  spe.cstr(spe.base + name_rva, 32), ord_base, nfuncs))
    fo = spe.off(spe.base + addrfuncs)
    rva401 = struct.unpack_from("<I", storm_raw, fo + (401 - ord_base) * 4)[0]
    va401 = spe.base + rva401
    rep.check(va401 == 0x1502B830, "B4 Storm!#401 VA=0x1502b830", hex(va401))
    body = list(sdis.range(va401, va401 + 0xE1))
    rep.check(body[-1].mnemonic == "ret" and body[-1].op_str == "0x10",
              "B5 #401 体尾 ret 0x10（体域 [0x1502b830,0x1502b911)）", "%08x %s %s" % (
                  body[-1].address, body[-1].mnemonic, body[-1].op_str))
    pins = [(0x1502B866, "mov", "edx, dword ptr [ebp + 0x10]"),
            (0x1502B869, "mov", "ecx, dword ptr [ebp + 0xc]"),
            (0x1502B86F, "call", "0x1502ad60"),
            (0x1502B878, "and", "ebx, 0xff"),
            (0x1502B881, "lea", "ecx, [ecx*8 + 0x15055770]"),
            (0x1502B889, "call", "dword ptr [0x15041120]"),
            (0x1502B88F, "mov", "esi, dword ptr [ebx*4 + 0x15056f80]"),
            (0x1502B8C9, "push", "dword ptr [ebp + 8]"),
            (0x1502B8D1, "push", "dword ptr [ebp + 0x14]"),
            (0x1502B8D4, "call", "0x1502b3b0"),
            (0x1502B8EE, "call", "dword ptr [0x15041124]")]
    got = [(i.address, i.mnemonic, i.op_str) for i in body if i.address in {q[0] for q in pins}]
    rep.check(got == pins, "B6 #401 体站钉（(tag,line) 哈希→&0xff 桶→桶记录 24B@0x15055770→桶临界区→"
              "子分配 (size,p4) push 对→0x1502b3b0）", "%d pins" % len(got))
    sub = list(sdis.range(0x1502B3B0, 0x1502B3B0 + 0x80))
    got = [(i.address, i.mnemonic, i.op_str) for i in sub if i.address in
           (0x1502B3B6, 0x1502B3BD, 0x1502B3C3, 0x1502B415, 0x1502B41F, 0x1502B422, 0x1502B429)]
    want = [(0x1502B3B6, "mov", "edi, dword ptr [ebp + 0xc]"),
            (0x1502B3BD, "cmp", "edi, 0x7fffffff"),
            (0x1502B3C3, "jbe", "0x1502b40a"),
            (0x1502B415, "test", "dword ptr [ebp + 8], 0x4000000"),
            (0x1502B41F, "cmovne", "eax, edx"),
            (0x1502B422, "test", "dword ptr [ebp + 8], 0x8000000"),
            (0x1502B429, "mov", "byte ptr [ebp + 0xc], al")]
    rep.check(got == want, "B7 子分配 0x1502b3b0＝size([ebp+0xc])≤0x7fffffff 门＋flags([ebp+8]) "
              "bit26/0x04000000·bit27/0x08000000 分支测试", "%d pins" % len(got))
    sites = e8_callers(pe, 0x6F120628)
    rows = []
    bad = 0
    p3neg = []
    p3min = p3max = None
    p4c = {}
    for s in sites:
        got4 = arg4_backward(pe, dis, s)
        if not got4:
            bad += 1
            continue
        size, nm, p3, p4 = got4
        rows.append((s, p4, p3))
        p4c[p4] = p4c.get(p4, 0) + 1
        if p3 < 0:
            p3neg.append((s, p3, p4))
        else:
            p3min = p3 if p3min is None else min(p3min, p3)
            p3max = p3 if p3max is None else max(p3max, p3)
    rep.check(len(sites) == 2615 and len(rows) == 873 and bad == 1742,
              "B8 Game.dll 全域 #401 站普查＝2615（E8）；反向连续 4-push 可解码 873／欠形 1742",
              "%d/%d/%d" % (len(sites), len(rows), bad))
    rep.check(p4c == {0: 753, 8: 120},
              "B9 第四参解码域恰 {0:753, 8:120}＝旗标（非尺寸非行号）", str(p4c))
    negdist = {}
    for _s, v, _f in p3neg:
        negdist[v] = negdist.get(v, 0) + 1
    rep.check(negdist == {-2: 107, -1: 16},
              "B10 第三参负哨兵 123 站＝{-2:107, -1:16}（无行号双哨兵；E-0313 −1 同证）", str(negdist))
    rep.check(p3min == 9 and p3max == 8692,
              "B11 第三参非负域 9..8692＝源行号域（E-0334 line=0x21/E-0338 0x1e1/E-0165 0x1ad 同读法）",
              "%d..%d" % (p3min, p3max))


# ---------------------------------------------------------------- ③ 95cb0 真体与合并界勘正
def section_95cb0(rep, pe, dis):
    rep.head("\n## C. ③FUN_6f095cb0 真体逐句＋EV17「1334B」合并界勘正（四函数连并重切）")
    end1 = ret_end(pe, dis, 0x6F095CB0)
    retop = ops_at(dis, 0x6F095DEA, 1)
    rep.check(end1 == 0x6F095DED and retop == [("ret", "4")],
              "C1 FUN_6f095cb0 真体尾＝ret 4 @0x6f095dea（排他界 0x6f095ded；体域 317B）",
              "%s %s" % (hex(end1), retop))
    b = pe.read(0x6F095DED, 4)
    rep.check(b == b"\xcc\xcc\xcc\x55", "C2 6f095ded-f0＝恰 3×int3 后接下一函数 push ebp"
              "（3-CC 间隙＜extent_of 4-CC 阈＝合并根因）", b.hex())
    merged = extent_of(pe, 0x6F095CB0)
    rep.check(merged == 0x6F0961E6 and 0x6F0961E6 - 0x6F095CB0 == 1334,
              "C3 EV17 ㊹ extent=0x6f0961e6 复现＝318+877+80+54 四函数连并界（勘正候选成立）",
              "%s (%d B)" % (hex(merged), merged - 0x6F095CB0))
    end2 = ret_end(pe, dis, 0x6F095DF0)
    end3 = ret_end(pe, dis, 0x6F096160)
    end4 = ret_end(pe, dis, 0x6F0961B0)
    rep.check((end2, end3, end4) == (0x6F09615D, 0x6F0961AF, 0x6F0961E6),
              "C4 四函数界＝95df0 877B(ret 8)/96160 79B(ret 4)/961b0 54B(ret)",
              "%s/%s/%s" % (hex(end2), hex(end3), hex(end4)))
    pins = [(0x6F095CDA, "mov", "esi, dword ptr [edx + 0x44]"),
            (0x6F095CF0, "cmp", "dword ptr [esi + 8], 0"),
            (0x6F095CFD, "test", "dword ptr [ecx + 0x48], 0x8000000"),
            (0x6F095D09, "call", "0x6f0907f0"),
            (0x6F095D1E, "test", "byte ptr [ecx + 0x48], 2"),
            (0x6F095D2B, "mov", "dword ptr [ebp - 0x20], 0"),
            (0x6F095D35, "not", "eax"),
            (0x6F095D4D, "call", "0x6f090750"),
            (0x6F095D54, "push", "0xde"),
            (0x6F095D59, "push", "0x6f95a540"),
            (0x6F095D5E, "push", "0x128"),
            (0x6F095D65, "call", "0x6f120628"),
            (0x6F095D7C, "call", "0x6f0c1730"),
            (0x6F095D8B, "call", "0x6f090440"),
            (0x6F095D93, "call", "0x6f092950"),
            (0x6F095DB2, "mov", "dword ptr [ecx], edx"),
            (0x6F095DEA, "ret", "4")]
    ins1 = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, 0x6F095CB0, end1) if i.address in {q[0] for q in pins}]
    rep.check(ins1 == pins, "C5 FUN_6f095cb0 真体逐句钉＝条件子帧实例化步进（[edx+0x44] 链计数→[esi+8]==0 门→"
              "def[+0x48]&0x8000000→6f0907f0→def[+0x48]&2→锚头三 dword 容器（事实㊶ 同形）→6f090750(ecx=edi,"
              "edx=[edi+0x68],(0,0,容器))→alloc(0x128,'0x6f95a540' tag,0xde,0)→6f0c1730→容器清理 6f090440/6f092950"
              "→链摘除 splice→ret 4）", "%d pins" % len(ins1))
    pins2 = [(0x6F095E29, "push", "0"), (0x6F095E2B, "push", "0x698"), (0x6F095E30, "push", "0x6f95a540"),
             (0x6F095E3E, "push", "0xc4"), (0x6F095E49, "call", "0x6f120628"),
             (0x6F095E6D, "call", "0x6f0bfb10"), (0x6F095E82, "call", "0x6f0516f0"),
             (0x6F095E89, "mov", "edx, 0x6f950d90"), (0x6F095EB1, "call", "0x6f0c0010"),
             (0x6F095EFD, "call", "dword ptr [0x6fbb9ca8]"), (0x6F095F1A, "call", "0x6f0c0b40"),
             (0x6F095F29, "call", "0x6f0c1100"), (0x6F095F56, "call", "0x6f096ac0"),
             (0x6F095F5E, "call", "0x6f0c1020"), (0x6F095F69, "call", "0x6f0bfa30"),
             (0x6F095F97, "call", "0x6f0bffc0"), (0x6F095FA6, "call", "0x6f0c0c20"),
             (0x6F095FB5, "call", "0x6f0c1400"), (0x6F095FD4, "call", "0x6f0c0d00"),
             (0x6F095FF2, "call", "0x6f0bd960"), (0x6F096010, "call", "0x6f0bd7c0"),
             (0x6F09607A, "call", "0x6f094fb0"), (0x6F0960AC, "call", "0x6f1205d4"),
             (0x6F0960BF, "call", "0x6f18cb00"), (0x6F096138, "call", "0x6f0bd8a0"),
             (0x6F096152, "call", "0x6f771125"), (0x6F09615A, "ret", "8")]
    ins2 = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, 0x6F095DF0, end2) if i.address in {q[0] for q in pins2}]
    rep.check(ins2 == pins2, "C6 FUN_6f095df0＝0xc4B 简单帧属性施加器（alloc(0xc4,同 tag,0x698,0)→ctor "
              "6f0bfb10(…,1,2,0)→def 名域 +0x18/+0x28/+0x40 经 6f0516f0（空串默认 0x6f950d90）→[0x6fbb9ca8] "
              "函数指针门（[eax+0x54]∧全局）→属性链 6f0c0010/0c0b40/0c1100/096ac0+0c1020(E-0255 CSimpleRender 面)"
              "/0bfa30/0bffc0/0c0c20/0c1400/0c0d00/0bd960/0bd7c0/094fb0→Storm!#578(0x6f1205d4)→0x18cb00→"
              "0bd8a0(SetPoint)→CRT cookie→ret 8）", "%d pins" % len(ins2))
    pins3 = [(0x6F096171, "mov", "eax, dword ptr [eax*4 + 0x6f95a4b8]"),
             (0x6F09619B, "call", "0x6f094de0"), (0x6F0961A4, "call", "dword ptr [ebp - 4]"),
             (0x6F0961E0, "call", "0x6f0b9f60")]
    ins34 = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, 0x6F096160, end4) if i.address in {q[0] for q in pins3}]
    rep.check(len(ins34) == 4, "C7 FUN_6f096160＝apply 型处理器派发（[esi+0x2c]→[0x6f95a4b8+idx*4]→"
              "6f094de0→[ebp-4] 间接）；FUN_6f0961b0＝+0x60..+0x6c 四浮点→6f0b9f60", "%d pins" % len(ins34))
    inv = body_calls(pe, dis, 0x6F095CB0, merged)
    direct = [(s, int(t, 16)) for s, t in inv if t.startswith("0x")]
    ind = [(s, t) for s, t in inv if not t.startswith("0x")]
    n1 = len([1 for s, _t in direct if s < 0x6F095DF0])
    n2 = len([1 for s, _t in direct if 0x6F095DF0 <= s < 0x6F096160])
    n3 = len([1 for s, _t in direct if 0x6F096160 <= s < 0x6F0961B0])
    n4 = len([1 for s, _t in direct if s >= 0x6F0961B0])
    rep.check((n1, n2, n3, n4) == (6, 28, 3, 1) and len(ind) == 2,
              "C8 EV17 inventory 40 站按真体重切＝6(FN1)+28(FN2)+3(FN3)+1(FN4) 直调＋2 间接"
              "（0x6f095efd=[0x6fbb9ca8]／0x6f0961a4=[ebp-4]）", "%d/%d/%d/%d+%d" % (n1, n2, n3, n4, len(ind)))
    targets = sorted(set(t for _s, t in direct))
    quals = []
    for t in targets:
        try:
            q = int3_end(pe, t) - t
        except Exception:
            q = -1
        quals.append((t, q))
    rep.check(all(q > 0 for _t, q in quals), "C9 逐目标定性表（机械 extent 全非零；库名交叉：6f120628=Storm!#401/"
              "6f1205d4=Storm!#578/6f0516f0=RCString 系(E-0054)/6f771125=CRT cookie(E-0127)/6f090750=帧实例化"
              "(EV10 事实㉟)/6f0c1020=CSimpleRender 面(E-0255)/6f0bd8a0=SetPoint(e0334)）",
              " ".join("%08x:%d" % (t, q) for t, q in quals))


# ---------------------------------------------------------------- ④ BN 四类边表
def section_bn(rep, pe, dis):
    rep.head("\n## D. ④BN 四类 slot55 逐屏 [esi/edi+off] 字段边表（成对形逐站解码）")
    for (nm, vt, fn), rows in BN_EDGES.items():
        ok = True
        got = []
        for site, prev, off in rows:
            ins = ins_window_back(pe, dis, site, 0x14) or []
            txt = [(i.mnemonic, i.op_str) for i in ins[-3:-1]]
            if len(txt) != 2:
                ok = False
                got.append((hex(site), "undecoded"))
                continue
            (m1, o1), (m2, o2) = txt
            exp1 = ("push", "dword ptr [%s + 0x%x]" % ("esi" if fn in (0x6F2B7560, 0x6F2B8690, 0x6F2B92C0) else "edi", off))
            # CustomJoinPanel 双链寄存器分流：segA=edi、segB=esi
            if fn == 0x6F2B92C0:
                reg = "edi" if site < 0x6F2B983A else "esi"
                exp1 = ("push", "dword ptr [%s + 0x%x]" % (reg, off))
            ecx_off = None
            if m2 == "mov" and o2.startswith("ecx, dword ptr ["):
                try:
                    ecx_off = int(o2.split("+ ")[1].rstrip("]"), 16)
                except (IndexError, ValueError):
                    ecx_off = None
            if (m1, o1) != exp1 or ecx_off != prev:
                ok = False
            got.append((hex(site), "%s %s | ecx=0x%x" % (m1, o1, ecx_off if ecx_off else 0)))
        rep.check(ok, "D %s（vt %08x／slot55 体 %08x）＝%d 边 %s"
                  % (nm, vt, fn, len(rows), "→".join("0x%x→0x%x" % (p, o) for _s, p, o in rows)),
                  " ; ".join(g[1] for g in got))
    rep.note("④定谳：BN 族四类字段边表全解（寄存器 esi/edi 双形）；C++ 成员名不可静态恢复＝offset 表即机械面；"
             "CCampaignMenu/CLoadingPlayerSlot/CSinglePlayerMenu/LMJoin/Chatroom 五域 EV17 既档。")


# ---------------------------------------------------------------- ⑤ 两 vtable RTTI
def section_vt(rep, pe):
    rep.head("\n## E. ⑤0x6f975d40/0x6f9922fc slot66 vtable RTTI 类身份与覆盖面")
    for vt, name in VT_NEW:
        got = rtti_name(pe, vt)
        rep.check(got == ".?AV%s@@" % name, "E vt %08x RTTI＝%s" % (vt, name), got)
        s66 = pe.u32(vt + 66 * 4)
        rep.check(s66 == 0x6F0AADD0, "E vt %08x slot66=0x6f0aadd0（与 CButtonFrame 同值）" % vt, hex(s66))
        diffs = []
        for slot in range(0, 72):
            a, b = pe.u32(vt + slot * 4), pe.u32(VT_CBF + slot * 4)
            if a != b:
                diffs.append((slot, hex(a)))
        want = VT_DIFF_975D40 if vt == 0x6F975D40 else VT_DIFF_9922FC
        rep.check(diffs == want, "E vt %08x 对 0x6f95b318 覆写槽集＝%d 槽" % (vt, len(want)),
                  str(diffs))
    same = [s for s in (43, 44, 60, 61, 65, 67)
            if pe.u32(0x6F975D40 + s * 4) == pe.u32(VT_CBF + s * 4)
            and pe.u32(0x6F9922FC + s * 4) == pe.u32(VT_CBF + s * 4)]
    rep.check(same == [43, 44, 60, 61, 65, 67],
              "E 两表焦点/通知槽 {43,44,60,61,65,67} 与 CButtonFrame 全同值（EV17 C22 对合维持）", str(same))


# ---------------------------------------------------------------- ⑥ 名表与全链
def section_style(rep, pe, dis):
    rep.head("\n## F. ⑥域B bit9↔+0x18c 位级映射闭环（名表→解析→装配→slot66）")
    ok = True
    for i, (np, name, flag, cls) in enumerate(STYLE_ROWS):
        o = STYLE_TABLE + i * 0xC
        d0, d1, d2 = struct.unpack_from("<III", pe.read(o, 12), 0)
        try:
            s = pe.cstr(d0, 32)
        except Exception:
            s = None
        if (d0, d1, d2) != (np, flag, cls) or s != name:
            ok = False
    rep.check(ok, "F1 名表 0x6f959b28＝11 项×0xC {名串,旗标位,类位号} 全钉（AUTODOWN→0x200@类位3／"
              "HIGHLIGHT→0x100@15／SHIFTDESELECT→0x200@15／EXCLUSIVE→0x200@14／ATLEASTONE→0x400@14）", "")
    rep.check(pe.read(0x6F956D8C, 3) == b" |\x00" and pe.read(0x6F956D90, 2) == b"|\x00"
              and pe.read(0x6F956D94, 4) == b" | \x00",
              "F2 分隔串钉＝解析集 \" |\"@0x6f956d8c／序列化连接 \"|\"@0x6f956d90（\" | \"@0x6f956d94 邻位）", "")
    ins = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, PARSE_HANDLER, 0x6F080543)]
    pins = [(0x6F0804D0, "push", "0"), (0x6F0804D2, "push", "0x6f956d8c"), (0x6F0804D7, "push", "0x80"),
            (0x6F0804EA, "call", "0x6f12068e"), (0x6F080506, "push", "dword ptr [esi + 0x6f959b28]"),
            (0x6F08050C, "call", "0x6f12070c"), (0x6F080515, "or", "edi, dword ptr [esi + 0x6f959b2c]"),
            (0x6F08051B, "add", "esi, 0xc"), (0x6F08051E, "cmp", "esi, 0x84"), (0x6F080540, "ret", "4")]
    got = [x for x in ins if x[0] in {q[0] for q in pins}]
    rep.check(got == pins, "F3 解析向 FUN_6f0804b0 全体钉＝Storm!#504 token 拷贝（0x6f12068e）→#508 逐名比对"
              "（0x6f12070c）→命中 or 旗标位（[esi+表+4]）→11 项×0xC 走查（esi<0x84）→ret 4"
              "（E-0255 ControlStyle 0x146→def+0x18c 对合）", "%d pins" % len(got))
    a = pe.raw[pe.off(PARSE_CLONE_A):pe.off(0x6F0804A3)]
    b = pe.raw[pe.off(PARSE_CLONE_B):pe.off(0x6F0805F3)]
    diff = [k for k in range(min(len(a), len(b))) if a[k] != b[k]]
    rep.check(len(a) == len(b) == 163 and diff == [32, 33, 34, 35, 75, 76, 109, 110, 153, 154],
              "F4 两克隆体 0x6f080400/0x6f080550＝163B 差异恰 10 字节＝四处 call rel32 尾字节（0x41f/0x44a/0x466/0x498）"
              "＝编译器克隆", "diff offs %s" % diff)
    rep.check(e8_callers(pe, PARSE_HANDLER) == [0x6F08041F, 0x6F08056F, 0x6F080C55]
              and e8_callers(pe, PARSE_CLONE_A) == [] and e8_callers(pe, PARSE_CLONE_B) == [],
              "F5 6f0804b0 E8 caller 恰 3＝两克隆＋0x6f080c55∈0x6f080c30（attr 派发宿主）；两克隆零 caller（表派发）", "")
    pins = [(0x6F080620, "test", "dword ptr [esi + 0x6f959b2c], eax"),
            (0x6F080628, "mov", "ecx, dword ptr [esi + 0x6f959b30]"),
            (0x6F08062E, "mov", "eax, 1"), (0x6F080633, "shl", "eax, cl"),
            (0x6F080635, "test", "dword ptr [ebp - 8], eax"),
            (0x6F08063F, "push", "0x6f956d90"), (0x6F080645, "call", "0x6f12063a"),
            (0x6F080652, "call", "0x6f12063a"), (0x6F080670, "ret", "8")]
    ins = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, SERIALIZER, 0x6F080673)]
    got = [x for x in ins if x[0] in {q[0] for q in pins}]
    rep.check(got == pins, "F6 序列化向 FUN_6f080600＝(ecx=flags, edx=kind, buf, cap)：flags∧entry.flag→"
              "kind∧(1<<entry.类位) 双门→Storm!#503 串接（\"|\" 连接，多项加连接符）→ret 8",
              "%d pins" % len(got))
    rep.check(e8_callers(pe, SERIALIZER) == [0x6F080DFE] and host_of(pe, dis, 0x6F080DFE) == 0x6F080DD0
              and e8_callers(pe, 0x6F080DD0) == [0x6F08025B] and host_of(pe, dis, 0x6F08025B) == 0x6F080250,
              "F7 序列化器消费链＝6f080dfe∈6f080dd0←6f08025b∈6f080250（唯一链）", "")
    pins = [(0x6F093E58, "mov", "esi, dword ptr [ebx + 0x19c]"),
            (0x6F093E64, "push", "0x200"), (0x6F093E69, "cmovle", "esi, eax"),
            (0x6F093E6C, "test", "dword ptr [ebx + 0x18c], 0x200"),
            (0x6F093E78, "call", "0x6f0be300"), (0x6F093E7F, "call", "0x6f0bf320"),
            (0x6F093E84, "test", "dword ptr [ebx + 0x18c], 0x400"),
            (0x6F093E90, "push", "0x400"), (0x6F093E97, "call", "0x6f0be300"),
            (0x6F093E9E, "call", "0x6f0bf320"),
            (0x6F093EB6, "call", "0x6f0516f0"), (0x6F093EC8, "call", "0x6f09ef40"),
            (0x6F093ED0, "call", "0x6f0b16b0"), (0x6F093EE9, "ret", "0xc")]
    ins = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, TRANSFER, 0x6F093EEC)]
    got = [x for x in ins if x[0] in {q[0] for q in pins}]
    rep.check(got == pins, "F8 装配步 FUN_6f093e40 全体钉＝ecx 宿主（+0x18c 旗标/+0x194 名数组/+0x19c 计数）"
              "edx=域B 承载：[ebx+0x18c]&0x200→置 be300／清 bf320（ecx=edi）；&0x400 同形；子件遍历"
              "（6f0516f0→6f09ef40 intern→6f0b16b0）→ret 0xc", "%d pins" % len(got))
    refs = dword_refs_all(pe, TRANSFER)
    rep.check(refs == [(".rdata", PTR_LAB + 0x38)],
              "F9 唯一引用＝PTR_LAB 0x6f95a4a0+0x38 槽14（apply 型处理器派发表＝EV10 事实㉟ 同表；零 E8/E9）",
              str(refs))
    end = ret_end(pe, dis, 0x6F095170)
    pins = [(0x6F095173, "cmp", "dword ptr [ebp + 8], 0"), (0x6F095179, "mov", "dword ptr [ebp + 8], 0x400"),
            (0x6F095181, "jmp", "0x6f0be300"), (0x6F095186, "mov", "dword ptr [ebp + 8], 0x400"),
            (0x6F09518E, "jmp", "0x6f0bf320")]
    ins = [(i.address, i.mnemonic, i.op_str) for i in seq(dis, 0x6F095170, end)]
    got = [x for x in ins if x[0] in {q[0] for q in pins}]
    rep.check(got == pins and dword_refs_all(pe, 0x6F095170) == [] and e8_callers(pe, 0x6F095170) == [],
              "F10 FUN_6f095170＝bit10 包装（arg?0x400:0x400→be300/bf320 尾跳）＝零引用未接线体（登记面）",
              "%d pins" % len(got))
    rep.note("⑥闭环定谳：FDF ControlStyle 名（E-0255 0x146 处理器→def+0x18c）→装配步 FUN_6f093e40 "
             "test [+0x18c]&0x200→域B(+0x1cc) bit9 置(be300)/清(bf320)→CButtonFrame 槽66 外态（EV17 事实㊷）"
             "＝按下(bit2)∧~bit9→0x67 Down／其余→0x66 Up ⇒ 域B bit9=ControlStyle AUTODOWN（类位3），"
             "按下回落 0x66 位级闭环；同位异类名（SHIFTDESELECT@15/EXCLUSIVE@14）与 bit10=ATLEASTONE@14 "
             "按 (1<<类位)∧kind 分流——位义随帧类域分流定谳。")


# ---------------------------------------------------------------- main
def main():
    global storm_raw
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    mode = "check" if "--check" in sys.argv else ("write" if "--write" in sys.argv else "run")
    dll_path = args[0] if args else os.path.normpath(os.path.join(
        HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
    storm_path = args[1] if len(args) > 1 else os.path.normpath(os.path.join(
        HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Storm.dll"))
    pe = PE(dll_path)
    dis = Dis(pe)
    storm_raw = open(storm_path, "rb").read()
    spe = PE(storm_path)
    sdis = Dis(spe)
    rep = Report()
    rep.head("# e0325n-focusxref-ev -- MENU-EV18 六沿留清账（E-0325 增补十二取证人；零桥 capstone；Game.dll+Storm.dll）")
    rep.head("Game.dll sha256=" + GAME_DLL_SHA256)
    rep.head("Storm.dll sha256=" + STORM_DLL_SHA256)
    section_gate(rep, pe, dis, dll_path, storm_path)
    section_callers(rep, pe, dis)
    section_alloc(rep, pe, dis, spe, sdis, storm_raw)
    section_95cb0(rep, pe, dis)
    section_bn(rep, pe, dis)
    section_vt(rep, pe)
    section_style(rep, pe, dis)
    rep.head("")
    rep.head("-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    out = "\n".join(rep.lines) + "\n"
    if mode == "write":
        if rep.failed:
            print("FAIL=%d -- 未写摘要" % rep.failed)
            sys.exit(1)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out.encode("utf-8"))
        print("WROTE %s (%d B) PASS=%d FAIL=%d SKIP=%d" % (
            SUMMARY_OUT, len(out.encode("utf-8")), rep.passed, rep.failed, rep.skipped))
    elif mode == "check":
        raw = open(SUMMARY_OUT, "rb").read()
        same = raw.decode("utf-8") == out
        print("CHECK %s" % ("IDENTICAL" if same else "DIFFERS"))
        if not same:
            sys.exit(1)
    else:
        print(out)
        print("-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
        sys.exit(1 if rep.failed else 0)


if __name__ == "__main__":
    main()
