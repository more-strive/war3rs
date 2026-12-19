# probe_menu_maplist9_ev.py -- MENU-MAPLIST7-EV 续棒（menu 台账 R511）零桥 capstone PE 直读取证探针
#   面：R510 沿留①②＝①0x6f0b40c0 原语业务名（CPopupMenu 域箭头帧换挂+重锚原语）②0x6f397660 SEH 大体业务名
#     （CReplayPanel::slot9 覆写体＝回放面板四按钮图标版本化重建体·PDB 锚＋COL 机读双证）。全部钉值来自本机
#     capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist7-ev-r509/build_probe9.py 机械产出零手抄，
#     钉值源 pins9.json）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist9_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist9-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R510 探针 harness 复用·SUMMARY_PATH 换新） ============
GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

DATA = open(GAME_DLL, "rb").read()
SHA = hashlib.sha256(DATA).hexdigest()
assert SHA == EXPECT_SHA256, SHA

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e + 20)[0]
_base = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for i in range(_nsec):
    s = DATA[_tbl + 40 * i: _tbl + 40 * (i + 1)]
    SECS.append((s[0:8].rstrip(b"\0").decode("ascii", "replace"), _base + struct.unpack_from("<I", s, 12)[0],
                 struct.unpack_from("<I", s, 8)[0], struct.unpack_from("<I", s, 20)[0], struct.unpack_from("<I", s, 16)[0]))


def va2off(va):
    for _n, sva, vsize, r0, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return r0 + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off:off + n]


def u32(va):
    b = raw(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA = TEXT[1]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp", "jcxz", "jecxz", "loop", "loope", "loopne")

PUSH = set(range(0x50, 0x58))
WHT = (b"\x55\x8b\xec", b"\x8b\xff\x55", b"\x6a\xff\x68", b"\x8b\xff\x8b")


def prologue_like(b):
    if b[0:3] in WHT:
        return "whitelist"
    if b[0] in PUSH:
        if b[1] == 0x8B and (b[2] & 0xC0) == 0xC0 and (b[2] & 7) in (1, 2):
            return "push+mov_r,r{ecx,edx}"
        if b[1] == 0x6A and b[3:5] in (b"\x8b\xf1", b"\x8b\xf2", b"\x8b\xf9", b"\x8b\xfa", b"\x8b\xd9", b"\x8b\xda"):
            return "push+imm8+mov"
        if b[1] == 0x8B and b[2] in (0x44, 0x4C) and b[3] == 0x24:
            return "push+mov_r,[esp+4]"
        if b[0] == 0x56 and b[1:3] in (b"\x8b\xf1", b"\x8b\xf2", b"\x8b\xf9", b"\x8b\xfa"):
            return "push esi+mov"
    if b[0:3] in (b"\x8b\x44\x24", b"\x8b\x4c\x24", b"\x8b\x54\x24", b"\x8b\x74\x24",
                  b"\x8d\x44\x24", b"\x8d\x4c\x24", b"\x8d\x54\x24") and b[3] == 0x04:
        return "mov/lea_r,[esp+4]"
    if b[0:2] in (b"\x83\xec", b"\x81\xec"):
        return "sub_esp"
    if b[0] in (0xB9, 0x68, 0xB8, 0x6A):
        return "imm_head"
    return None


def walk(start, maxn=6000):
    seq = []
    va = start
    notes = []
    indirect = False
    while True:
        b = raw(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", notes
        if b[0] == 0xCC:
            return seq, va, "hit_cc", notes
        try:
            ins = next(MD.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", notes
        seq.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        size = ins.size
        nxt = va + size
        if ins.mnemonic == "jmp" and not ins.op_str.startswith("0x"):
            indirect = True
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = raw(nxt, 1)
            cc = 0
            while nb == b"\xcc":
                cc += 1
                nb = raw(nxt + cc, 1)
            ok = True
            for (a, hx, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and int(a, 16) + len(hx) // 2 == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, notes
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless", notes
                notes.append("jmp@%s internal/unresolved, continue" % hex(ins.address))
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, notes
            nb8 = raw(nxt, 8) or b""
            pl = prologue_like(nb8)
            if ok and pl is not None and not indirect:
                notes.append("seamless-prologue:%s@%s" % (pl, hex(nxt)))
                return seq, nxt, "ret_seamless_prologue", notes
            if not ok:
                notes.append("ret@%s targets beyond, continue" % hex(ins.address))
            elif indirect:
                notes.append("ret@%s no pad, indirect, continue" % hex(ins.address))
            else:
                notes.append("ret@%s no pad inconclusive (%s), continue" % (hex(ins.address), pl))
            va = nxt
            continue
        va = nxt
        if len(seq) > maxn:
            return seq, va, "too_long", notes


def census(target):
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    st = []
    for op in (b"\xe8", b"\xe9"):
        i = 0
        while True:
            i = tb.find(op, i)
            if i < 0:
                break
            rel = struct.unpack_from("<i", tb, i + 1)[0]
            if TEXT_VA + i + 5 + rel == target:
                st.append((TEXT_VA + i, "E8" if op == b"\xe8" else "E9"))
            i += 1
    return st


def find_dword_refs(fn):
    tgt = struct.pack("<I", fn)
    hits = []
    for (_n, sva, vsize, r0, rsize) in SECS:
        if r0 == 0 or rsize == 0 or _n == ".text":
            continue
        blob = DATA[r0:r0 + rsize]
        j = 0
        while True:
            j = blob.find(tgt, j)
            if j < 0:
                break
            hits.append((sva + j, _n))
            j += 1
    return hits


def read_cstr(va, maxn=160):
    off = va2off(va)
    if off is None:
        return None
    end = DATA.find(b"\0", off, off + maxn)
    if end < 0:
        return None
    b = DATA[off:end]
    try:
        return b.decode("ascii")
    except UnicodeDecodeError:
        return None


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 ① FUN_6f0b40c0＝箭头帧换挂+重锚原语 ============
seqc, endc, kindc, _ = walk(0x6F0B40C0)
ck("E1.b40c0_ext", hex(endc) == "0x6f0b4152" and kindc == "ret_cc14" and len(seqc) == 42, "ext 146B/42")
P_B40C0 = [('0x6f0b40c0', '55', 'push', 'ebp'), ('0x6f0b40c1', '8bec', 'mov', 'ebp, esp'), ('0x6f0b40c3', '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'), ('0x6f0b40c6', '56', 'push', 'esi'), ('0x6f0b40c7', '57', 'push', 'edi'), ('0x6f0b40c8', '8bf9', 'mov', 'edi, ecx'), ('0x6f0b40ca', '6a01', 'push', '1'), ('0x6f0b40cc', '8b87ec010000', 'mov', 'eax, dword ptr [edi + 0x1ec]'), ('0x6f0b40d2', '8990e8010000', 'mov', 'dword ptr [eax + 0x1e8], edx'), ('0x6f0b40d8', '8b8fec010000', 'mov', 'ecx, dword ptr [edi + 0x1ec]'), ('0x6f0b40de', '81c1b4000000', 'add', 'ecx, 0xb4'), ('0x6f0b40e4', '85d2', 'test', 'edx, edx'), ('0x6f0b40e6', '7526', 'jne', '0x6f0b410e'), ('0x6f0b40e8', 'e8638a0000', 'call', '0x6f0bcb50'), ('0x6f0b40ed', '6a01', 'push', '1'), ('0x6f0b40ef', '83ec08', 'sub', 'esp, 8'), ('0x6f0b40f2', '8db7b4000000', 'lea', 'esi, [edi + 0xb4]'), ('0x6f0b40f8', 'c744240400000000', 'mov', 'dword ptr [esp + 4], 0'), ('0x6f0b4100', 'c7042400000000', 'mov', 'dword ptr [esp], 0'), ('0x6f0b4107', '6a06', 'push', '6'), ('0x6f0b4109', '56', 'push', 'esi'), ('0x6f0b410a', '6a00', 'push', '0'), ('0x6f0b410c', 'eb24', 'jmp', '0x6f0b4132'), ('0x6f0b410e', 'e83d8a0000', 'call', '0x6f0bcb50'), ('0x6f0b4113', '6a01', 'push', '1'), ('0x6f0b4115', '83ec08', 'sub', 'esp, 8'), ('0x6f0b4118', '8db7b4000000', 'lea', 'esi, [edi + 0xb4]'), ('0x6f0b411e', 'c744240400000000', 'mov', 'dword ptr [esp + 4], 0'), ('0x6f0b4126', 'c7042400000000', 'mov', 'dword ptr [esp], 0'), ('0x6f0b412d', '6a00', 'push', '0'), ('0x6f0b412f', '56', 'push', 'esi'), ('0x6f0b4130', '6a06', 'push', '6'), ('0x6f0b4132', '8b8fec010000', 'mov', 'ecx, dword ptr [edi + 0x1ec]'), ('0x6f0b4138', '81c1b4000000', 'add', 'ecx, 0xb4'), ('0x6f0b413e', 'e85d970000', 'call', '0x6f0bd8a0'), ('0x6f0b4143', '6a00', 'push', '0'), ('0x6f0b4145', '8bce', 'mov', 'ecx, esi'), ('0x6f0b4147', 'e8e4940000', 'call', '0x6f0bd630'), ('0x6f0b414c', '5f', 'pop', 'edi'), ('0x6f0b414d', '5e', 'pop', 'esi'), ('0x6f0b414e', '5d', 'pop', 'ebp'), ('0x6f0b414f', 'c20400', 'ret', '4')]
ck("E1.b40c0_seq", [tuple(x) for x in seqc] == [tuple(x) for x in P_B40C0], "seq42")
ck("E1.b40c0_head", raw(0x6F0B40C0, 3).hex() == '558bec', "55 8b ec")
_dc = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqc}
ck("E1.b40c0_argstore", _dc[0x6F0B40D2][3] == 'dword ptr [eax + 0x1e8], edx',
   "arg 写 [+0x1ec] 内层 CMenu +0x1e8（PopupArrowFrame 槽·e0315④ join）")
ck("E1.b40c0_thumb", _dc[0x6F0B40E8][3] == '0x6f0bcb50' and _dc[0x6F0B410E][3] == '0x6f0bcb50',
   "拇指清锚两支（e0325g join）")
ck("E1.b40c0_setpoint", _dc[0x6F0B413E][3] == '0x6f0bd8a0' and _dc[0x6F0B4107][3] == '6' and _dc[0x6F0B412D][3] == '0',
   "SetPoint 锚 6(RIGHT)/0(LEFT) arg 定向两支（0x6f0bd8a0 六参序·e0331/E-0222 join）")
ck("E1.b40c0_tail", _dc[0x6F0B4147][3] == '0x6f0bd630' and _dc[0x6F0B4143][3] == '0', "尾 0x6f0bd630(0)")
C_C0 = [(1866037912, 'E8')]
ck("E1.b40c0_census", census(0x6F0B40C0) == [(a, k) for a, k in C_C0], "E8 恰 1 {0x6f397a98∈FUN_6f397660}")
ck("E1.b40c0_dword", find_dword_refs(0x6F0B40C0) == [], "dword 零＝非 vt 成员")

# ============ E2 ② FUN_6f397660＝CReplayPanel::slot9 覆写体＝回放面板图标版本化重建体 ============
seqA, endA, kindA, _ = walk(0x6F397660)
ck("E2.a97660_ext", hex(endA) == "0x6f397b5e" and kindA == "ret_cc2" and len(seqA) == 329, "ext 1278B/329")
ck("E2.a97660_head", raw(0x6F397660, 3).hex() == '558bec', "55 8b ec（SEH 帧 0x6f8e024c 处理器）")
_dA = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqA}
_ANCHOR = "0x6f993bd0"
ck("E2.a97660_pdb4", all(_dA[s][3] == _ANCHOR for s in (0x6F397701, 0x6F3977CB, 0x6F39788F, 0x6F397956))
   and read_cstr(int(_ANCHOR, 16)).endswith("UI/CReplayPanel.cpp"), "PDB 锚 4 站全推 CReplayPanel.cpp")
_ANCHOR_STR = 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CReplayPanel.cpp'
ck("E2.pdb_str", read_cstr(0x6F993BD0) == _ANCHOR_STR, "PDB 串实读")
VN = [[a, ops, s] for (a, ops, s) in [('0x6f397751', '0x6f993c20', 'ReplayPauseIcon'), ('0x6f39776b', '0x6f993c30', 'ReplayPauseIconDisabled'), ('0x6f39781b', '0x6f993c60', 'ReplaySpeedUpIcon'), ('0x6f397835', '0x6f993c74', 'ReplaySpeedUpIconDisabled'), ('0x6f3978df', '0x6f993ca8', 'ReplaySpeedDownIcon'), ('0x6f3978f9', '0x6f993cbc', 'ReplaySpeedDownIconDisabled'), ('0x6f3979a6', '0x6f993cf4', 'ReplayRestartIcon'), ('0x6f3979c0', '0x6f993d08', 'ReplayRestartIconDisabled')]]
ck("E2.ver_names8", all(read_cstr(int(ops, 16)) == s and _dA[int(a, 16)][3] == '0x6f324ad0' for (a, ops, s) in VN)
   and len(VN) == 8, "版本化名解析 8 站名实读（名指针在站前导 mov ecx,imm＝builder 机械配对）")
_ver_expect = {'0x6f993c20': 'ReplayPauseIcon', '0x6f993c30': 'ReplayPauseIconDisabled', '0x6f993c60': 'ReplaySpeedUpIcon', '0x6f993c74': 'ReplaySpeedUpIconDisabled', '0x6f993ca8': 'ReplaySpeedDownIcon', '0x6f993cbc': 'ReplaySpeedDownIconDisabled', '0x6f993cf4': 'ReplayRestartIcon', '0x6f993d08': 'ReplayRestartIconDisabled'}
_got = {hex(v): read_cstr(v) for v in (0x6F993C20, 0x6F993C30, 0x6F993C60, 0x6F993C74, 0x6F993CA8, 0x6F993CBC, 0x6F993CF4, 0x6F993D08)}
ck("E2.ver_names_full", _got == _ver_expect, "Replay{Pause,SpeedUp,SpeedDown,Restart}Icon+Disabled 八名全表")
# FUN_6f324ad0 解析族 8 站（e0124 版本化名解析族 join）
_res = [(a, ops) for (a, hx, mn, ops) in seqA if mn == "call" and ops == "0x6f324ad0"]
ck("E2.res8", len(_res) == 8 and _res[0][0] == '0x6f397751' and _res[-1][0] == '0x6f3979c0',
   "FUN_6f324ad0 版本化名解析 8 站（e0124 族 join）")
# ReplayVisionMenu 按名查帧站＋[esi+0x154]/[esi+0x158] 存站
ck("E2.vision_menu", _dA[0x6F397A4F][3] == 'ecx, 0x6f993d68' and _dA[0x6F397A54][3] == '0x6f09ef40'
   and _dA[0x6F397A59][3] == 'dword ptr [esi + 0x158], eax'
   and _dA[0x6F397A42][3] == 'dword ptr [esi + 0x154], eax',
   "ReplayVisionMenu 按名查帧→[esi+0x158]·前件存 [esi+0x154]")
ck("E2.vision_str", read_cstr(0x6F993D68) == 'ReplayVisionMenu', "帧名实读 ReplayVisionMenu")
# 上游通道＝纯 vt slot9
ck("E2.a97660_census", census(0x6F397660) == [], "E8/E9 双零")
ck("E2.a97660_dword", find_dword_refs(0x6F397660) == [(0x6F993B58, '.rdata')], "dword 恰 1＝vt 槽位")
ck("E2.vt_walk", u32(0x6F993B58) == 0x6F397660 and u32(0x6F993B34 - 4) != 0 and u32(u32(0x6F993B34 - 4)) == 0,
   "槽值==本体·COL 头 sig 0")
_td = u32(u32(0x6F993B34 - 4) + 12)
ck("E2.vt_td", read_cstr(_td + 8) == '.?AVCReplayPanel@@', "COL→TD＝.?AVCReplayPanel@@")
ck("E2.slot_no", (0x6F993B58 - 0x6F993B34) // 4 == 9 and u32(0x6F95CBF4 + 36) == 0x6F099210,
   "slot9（CControl vt 0x6f95cbf4 slot9 基值 0x6f099210＝渲染域槽·e0325l join）＝覆写关系")

# ============ E3 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None

ck("E3.r510_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist8_ev.py") or b"").hexdigest()
   == "710a8e582080d161b698500deabc8df7b3e673f0545406e2b53eef0d337eedd4", "sha256")
ck("E3.r510_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist8-ev.txt") or b"").hexdigest()
   == "ba6203599e1814ecedd1d306f6d4f497b8d889cb140734f23fc0607655b117f5", "sha256")
ck("E3.e0273_r510", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST8-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "R510 节 join")
ck("E3.e0273_residue", _blob("docs/evidence/e0273.md") and "②0x6f397660 SEH 大体业务名".encode("utf-8") in _blob("docs/evidence/e0273.md"), "R510 沿留行 provenance（本窗消费对象）")
ck("E3.e0124", _blob("docs/evidence/e0124.md") and "版本化名解析族：FUN_6f324ad0".encode("utf-8") in _blob("docs/evidence/e0124.md"), "版本化名族 join")
ck("E3.e0315", _blob("docs/evidence/e0315.md") and "PopupArrowFrame".encode("utf-8") in _blob("docs/evidence/e0315.md"), "+0x1e8 槽名 join")
ck("E3.e0325g", _blob("evidence/summaries/e0325g-chatwrap-ev.txt") and "拇指清锚 FUN_6f0bcb50".encode("utf-8") in _blob("evidence/summaries/e0325g-chatwrap-ev.txt"), "拇指清锚 join")
ck("E3.e0325l", _blob("evidence/summaries/e0325l-tabring-ev.txt") and "槽9 渲染域".encode("utf-8") in _blob("evidence/summaries/e0325l-tabring-ev.txt"), "slot9 渲染域既档 join")
ck("E3.e0331", _blob("docs/evidence/e0331.md") and "FUN_6f0bd8a0".encode("utf-8") in _blob("docs/evidence/e0331.md"), "SetPoint 六参序 join")
ck("E3.e0055", _blob("docs/evidence/e0055.md") and "FUN_6f0ca0f0=CScreenFrame 声音槽获取".encode("utf-8") in _blob("docs/evidence/e0055.md"), "声音槽 join（R510 已档复核）")
ck("E3.e0233", _blob("docs/evidence/e0233.md") and "SetParent(父,1,1)".encode("utf-8") in _blob("docs/evidence/e0233.md"), "SetParent join（R510 已档复核）")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST9-EV 摘要（menu 台账 R511·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R510 沿留①②（①0x6f0b40c0 原语业务名 ②0x6f397660 SEH 大体业务名）")
    A.append("")
    A.append("== ① FUN_6f0b40c0＝CPopupMenu 域箭头帧换挂+重锚原语（R510 沿留① 闭合） ==")
    A.append("  [0x6f0b40c0,0x6f0b4152) ret_cc14 42 条 146B 全 SEQ 钉（head 55 8b ec）＝arg=[ebp+8]→写 [+0x1ec] 内层 CMenu 的 +0x1e8（PopupArrowFrame 槽·e0315④ join）→0x6f0bcb50 拇指清锚两支（e0325g join）→0x6f0bd8a0 SetPoint 锚 6(RIGHT)/0(LEFT) arg 定向两支（六参序·e0331/E-0222 join）→尾 0x6f0bd630(0)＝箭头帧换挂+重锚（arg 定向 RIGHT/LEFT）")
    A.append("  census E8 恰 1 {0x6f397a98∈FUN_6f397660}·dword 零＝非 vt 成员＝FUN_6f397660（CReplayPanel::slot9）专用辅助（R510 caller 站窗 push 1→RIGHT 锚）")
    A.append("")
    A.append("== ② FUN_6f397660＝CReplayPanel::slot9 覆写体＝回放面板四按钮图标版本化重建体（R510 沿留② 闭合） ==")
    A.append("  [0x6f397660,0x6f397b5e) ret_cc2 329 条 1278B（head 55 8b ec·SEH 帧 0x6f8e024c）＝**类名机读双证**＝PDB 锚 4 站 {0x6f397701/0x6f3977cb/0x6f39788f/0x6f397956} 全推 'CReplayPanel.cpp'＋COL 走查 {vtbase 0x6f993b34·slot9·TD .?AVCReplayPanel@@·槽值==本体}")
    A.append("  体语义＝回放面板四按钮图标版本化重建＝**FUN_6f324ad0 版本化名解析 8 站**（e0124 族 join·站 {0x6f397751/0x6f39776b/0x6f39781b/0x6f397835/0x6f3978df/0x6f3978f9/0x6f3979a6/0x6f3979c0}·名实参 mov ecx,imm 八串全实读）＝**ReplayPauseIcon/ReplayPauseIconDisabled/ReplaySpeedUpIcon/ReplaySpeedUpIconDisabled/ReplaySpeedDownIcon/ReplaySpeedDownIconDisabled/ReplayRestartIcon/ReplayRestartIconDisabled**（暂停/加速/减速/重启四钮 常态+禁用态）")
    A.append("  PopupMenu 族挂接链＝0x6f3bae40→[esi+0x154]＋按名查帧 0x6f09ef40('ReplayVisionMenu'@0x6f993d68)→[esi+0x158]→0x6f0b4280 一次性挂父→0x6f0b40c0(1) 箭头右锚→0x6f0b4070(0xe0069,edi,1) 事件注册＝R510 站窗全链语境闭合")
    A.append("  通道＝census E8/E9 双零＋dword 恰 1 {0x6f993b58 .rdata}＝纯 vt slot9 覆写成员（CControl vt 0x6f95cbf4 slot9 基值 0x6f099210＝渲染域槽·e0325l『槽9 渲染域』既档 join）＝业务名＝**CReplayPanel::slot9 渲染覆写体（回放面板图标版本化重建）**")
    A.append("")
    A.append("== 验证 ==")
    A.append("  checks=" + str(len(CHECKS)) + " pass=" + str(sum(1 for _, ok, _ in CHECKS if ok)) + " fail=" + str(len(FAILS)))
    return chr(10).join(A) + chr(10)


if "--write" in sys.argv and not FAILS:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline=chr(10)).write(build_summary())
    print("written:", SUMMARY_PATH)
if "--check" in sys.argv:
    _old = open(SUMMARY_PATH, "rb").read()
    _new = build_summary().encode("utf-8")
    if _old == _new:
        print("CHECK SAME", hashlib.sha256(_old).hexdigest())
    else:
        print("CHECK MISMATCH disk=%s built=%s" % (hashlib.sha256(_old).hexdigest(), hashlib.sha256(_new).hexdigest()))
        FAILS.append(("CHECK.summary_mismatch", ""))
print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
