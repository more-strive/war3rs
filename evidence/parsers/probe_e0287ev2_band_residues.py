# -*- coding: utf-8 -*-
"""
probe_e0287ev2_band_residues.py — MENU-E0287-EV2（E-0287 增补，2026-12-09 菜单线纯取证窗）
屏22 CLoadingPlayerSlot 消费注记九项沿留清账（就绪流生产方／+0x1e4 门／+0x25c bit6／行高 vt+0x1c／
FUN_6f0bd7c0 容器高／进度值与计时器族／FUN_6f2ddef0 标题行／+0x270 与 FUN_6f039860／名字解析链）。
零桥：本地 PE capstone 静态字节锚（§1）＋uc_emu32 真字节执行台机械对拍（§2–§7）。
零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；只读盘面文件。

用法：
  python -I evidence/parsers/probe_e0287ev2_band_residues.py            # stdout
  python -I evidence/parsers/probe_e0287ev2_band_residues.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/probe_e0287ev2_band_residues.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0287ev2-band-residues.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LOADING_FDF_SHA = "ae5ed0b09aa64d9b93c55330c7dfe8d970f75d2e5f1f60bb1440653da76b4d19"  # E-0287D⑩

sys.path.insert(0, HERE)
import capstone  # noqa: E402
import probe_e0166_bind55 as e166  # noqa: E402

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


# ---------------------------------------------------------------------------
# PE 直读
D = open(GAME_DLL, "rb").read()
_PE = struct.unpack_from("<I", D, 0x3C)[0]
_nsec = struct.unpack_from("<H", D, _PE + 6)[0]
_opt = _PE + 24
_img = struct.unpack_from("<I", D, _opt + 28)[0]
_tbl = _opt + struct.unpack_from("<H", D, _PE + 20)[0]
SECS = []
for _i in range(_nsec):
    _s = D[_tbl + 40 * _i:_tbl + 40 * (_i + 1)]
    _nm = _s[0:8].rstrip(b"\0").decode("latin1")
    _vsz, _va, _rsz, _ra = struct.unpack_from("<IIII", _s, 8)
    SECS.append((_nm, _img + _va, _vsz, _ra, _rsz))


def va2off(va):
    for _nm, sva, vsz, ra, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return ra + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def u32(va):
    return struct.unpack_from("<I", D, va2off(va))[0]


def f32(va):
    return struct.unpack_from("<f", D, va2off(va))[0]


def cstr(va, maxn=96):
    off = va2off(va)
    end = D.find(b"\0", off, off + maxn)
    return D[off:end].decode("latin-1", "replace")


def insns(va, n):
    """自 va 线性解码 n 条，返回 [(mnemonic, op_str)]（确定性）。"""
    out = []
    for ins in MD.disasm(D[va2off(va):va2off(va) + 16 * n + 64], va):
        out.append((ins.mnemonic, ins.op_str))
        if len(out) >= n:
            break
    return out


def anchor(label, va, want):
    got = insns(va, len(want))
    chk(label, got == want, "0x%08x %s" % (va, got[:2]))


def hx(va, n):
    return bb(va, n).hex()


def f32r(x):
    """python 数→f32 位型 round-trip。"""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def call_targets(lo, hi):
    """[lo,hi) 内 E8/E9 目标集合（相对调用面锚）。"""
    off0 = va2off(lo)
    body = D[off0:off0 + (hi - lo)]
    out = []
    for i in range(len(body) - 5):
        if body[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            out.append((lo + i, body[i], (lo + i + 5 + rel) & 0xFFFFFFFF))
    return out


def rel32_sites(target, lo=0x6F001000, hi=0x6F8C4000):
    """全 .text 内指向 target 的 E8/E9 站。"""
    t0 = va2off(lo)
    body = D[t0:t0 + (hi - lo)]
    out = []
    for i in range(len(body) - 5):
        if body[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            if ((lo + i + 5 + rel) & 0xFFFFFFFF) == target:
                out.append(lo + i)
    return out


p("# E-0287 增补 MENU-E0287-EV2（12-09）：屏22 消费注记九项沿留清账（probe_e0287ev2_band_residues.py）")
p("Game.dll sha256=%s（逐字节复算）" % hashlib.sha256(D).hexdigest())
p("工具：capstone %s（静态锚）＋uc_emu32（真字节执行台，Storm/MSVCR 导入桩替身）" % capstone.__version__)
p("")

# ---------------------------------------------------------------------------
# §0 身份
p("== §0 身份与语料基座 ==")
chk("S0.game_sha", hashlib.sha256(D).hexdigest() == EXPECTED_GAME_SHA, EXPECTED_GAME_SHA[:16])
ROOT = DATA_DIR
tables = e166.explode_tables()
_fdf_arch, _fdf_raw = e166.read_effective(ROOT, "UI\\FrameDef\\Glue\\Loading.fdf", tables)
chk("S0.loading_fdf", _fdf_arch == "War3xLocal.mpq"
    and hashlib.sha256(_fdf_raw).hexdigest() == LOADING_FDF_SHA,
    "生效档=%s sha=%s（E-0287D⑩ 复钉）" % (_fdf_arch, hashlib.sha256(_fdf_raw).hexdigest()[:16]))


def parse_strings(txt):
    """GlobalStrings.fdf：KEY "值" 行表（// 注释剥离）。"""
    out = {}
    for line in txt.splitlines():
        s = line.split("//")[0]
        m = re.match(r'\s*([A-Za-z_0-9]+)\s+"(.*)"\s*,?\s*$', s)
        if m:
            out[m.group(1)] = m.group(2)
    return out


_gs_arch, _gs_raw = e166.read_effective(ROOT, "UI\\FrameDef\\GlobalStrings.fdf", tables)
GS = parse_strings(_gs_raw.decode("utf-8-sig", "replace"))
KEYS = ["TEAM_FORMAT", "COLON_REFEREES", "COLON_OBSERVERS", "REFEREE", "OBSERVER", "PLAYER",
        "HUMAN", "ORC", "NIGHT_ELF", "UNDEAD", "RANDOM", "UNKNOWN"]
chk("S0.l10n_keys", all(k in GS for k in KEYS), "GlobalStrings.fdf 生效档=%s" % _gs_arch)
chk("S0.l10n_vals", (GS["TEAM_FORMAT"], GS["COLON_REFEREES"], GS["COLON_OBSERVERS"], GS["REFEREE"],
                     GS["OBSERVER"], GS["PLAYER"], GS["HUMAN"], GS["ORC"], GS["UNDEAD"],
                     GS["RANDOM"], GS["UNKNOWN"])
    == ("队伍%d", "裁判：", "观看者：", "裁判", "观看者", "玩家", "人族", "兽族", "不死族", "随机", "未知的"),
    "TEAM_FORMAT=%r COLON_REFEREES=%r COLON_OBSERVERS=%r REFEREE=%r OBSERVER=%r PLAYER=%r "
    "HUMAN=%r ORC=%r UNDEAD=%r RANDOM=%r UNKNOWN=%r NIGHT_ELF=%r"
    % (GS["TEAM_FORMAT"], GS["COLON_REFEREES"], GS["COLON_OBSERVERS"], GS["REFEREE"],
       GS["OBSERVER"], GS["PLAYER"], GS["HUMAN"], GS["ORC"], GS["UNDEAD"], GS["RANDOM"],
       GS["UNKNOWN"], GS["NIGHT_ELF"]))

_misc_arch, _misc_raw = e166.read_effective(ROOT, "UI\\MiscUI.txt", tables)
FONT_HEADER = None
_in_fh = False
for _line in _misc_raw.decode("utf-8-sig", "replace").splitlines():
    s = _line.split("//")[0].strip()
    if s.lower().startswith("[fontheights]"):
        _in_fh = True
        continue
    if _in_fh:
        if s.startswith("["):
            _in_fh = False
        elif "=" in s:
            k, v = s.split("=", 1)
            if k.strip() == "LoadingTeamHeader":
                FONT_HEADER = v.strip().strip('"')
chk("S0.font_header", FONT_HEADER is not None,
    "[FontHeights] LoadingTeamHeader=%r（生效档=%s；FUN_6f2ddef0 字高源）" % (FONT_HEADER, _misc_arch))
p("")

# ---------------------------------------------------------------------------
# §1 静态字节锚（capstone 指令文本＋原始字节＋表直读）
p("== §1 静态锚：对象/门/事件链/计时器族/带机制 ==")

# 1.1 CLoading ctor 0x6f2a7ac0：双 vtable/态3/内嵌计时器/字段清零
anchor("S1.ctor_vt", 0x6F2A7B02, [("mov", "dword ptr [esi], 0x6f9836d0")])
anchor("S1.ctor_vt2", 0x6F2A7B08, [("mov", "dword ptr [esi + 0xb4], 0x6f9837b8")])
anchor("S1.ctor_state", 0x6F2A7B12, [("mov", "dword ptr [esi + 0x168], 3")])
anchor("S1.ctor_timer", 0x6F2A7B1C, [("call", "0x6f7c0290")])
anchor("S1.ctor_zero1e4", 0x6F2A7B7D, [("mov", "dword ptr [esi + 0x1e4], 0")])
anchor("S1.ctor_zero1f0", 0x6F2A7B87, [("mov", "dword ptr [esi + 0x1f0], 0")])
chk("S1.ctor_rtti", cstr(u32(u32(0x6f9836d0 - 4) + 0xc) + 8).startswith(".?AVCLoading@@"),
    "TD 名=%s" % cstr(u32(u32(0x6f9836d0 - 4) + 0xc) + 8))

# 1.2 CEventTimer 内嵌构造/析构/布防/拆布防/到期 thunk
anchor("S1.tmr_ctor", 0x6F7C0290, [("mov", "dword ptr [ecx + 4], 0"),
                                    ("mov", "eax, ecx"),
                                    ("mov", "dword ptr [ecx], 0x6fa5d8d4"),
                                    ("mov", "dword ptr [ecx + 0x14], 0"), ("ret", "")])
anchor("S1.tmr_dtor", 0x6F7C02E0, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "-1")])
anchor("S1.tmr_dtor_vt", 0x6F7C0309, [("mov", "dword ptr [esi], 0x6fa5d8d4")])
anchor("S1.tmr_dtor_reset", 0x6F7C031B, [("mov", "dword ptr [esi], 0x6f95214c")])
anchor("S1.tmr_dtor_unarm", 0x6F7C0316, [("call", "0x6f7c0420")])
anchor("S1.tmr_unarm", 0x6F7C0420, [("push", "esi"), ("mov", "esi, ecx"),
                                    ("mov", "ecx, dword ptr [esi + 0x14]"),
                                    ("test", "ecx, ecx"), ("je", "0x6f7c0452"),
                                    ("call", "0x6f057790")])
anchor("S1.tmr_unarm_rst", 0x6F7C042F, [("mov", "dword ptr [esi + 0x14], 0"),
                                        ("mov", "dword ptr [esi + 0x10], 0"),
                                        ("mov", "dword ptr [esi + 0x18], 0xffffffff"),
                                        ("mov", "dword ptr [esi + 0xc], 0"),
                                        ("mov", "dword ptr [esi + 8], 0")])
anchor("S1.tmr_arm", 0x6F7C0480, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"),
                                  ("mov", "esi, ecx"), ("cmp", "dword ptr [esi + 0x14], 0")])
anchor("S1.tmr_arm_gate", 0x6F7C0491, [("movss", "xmm0, dword ptr [ebp + 8]"),
                                       ("comiss", "xmm0, dword ptr [0x6f950d84]"),
                                       ("jbe", "0x6f7c04d0")])
anchor("S1.tmr_arm_thunk", 0x6F7C04A7, [("mov", "ecx, 0x6f7c0560"), ("call", "0x6f057d50")])
anchor("S1.tmr_arm_fields", 0x6F7C04B1, [("movss", "xmm0, dword ptr [ebp + 8]"),
                                         ("mov", "dword ptr [esi + 0x14], eax"),
                                         ("mov", "eax, dword ptr [ebp + 0x14]"),
                                         ("mov", "dword ptr [esi + 0xc], eax"),
                                         ("mov", "eax, dword ptr [ebp + 0x10]"),
                                         ("mov", "dword ptr [esi + 8], eax"),
                                         ("mov", "eax, dword ptr [ebp + 0xc]"),
                                         ("movss", "dword ptr [esi + 0x10], xmm0"),
                                         ("mov", "dword ptr [esi + 0x18], eax")])
anchor("S1.tmr_thunk", 0x6F7C0560, [("mov", "eax, dword ptr [edx + 0x18]"),
                                    ("mov", "dword ptr [0x6fb6a96c], eax"),
                                    ("movss", "xmm0, dword ptr [ecx]"),
                                    ("mov", "ecx, edx"),
                                    ("movss", "dword ptr [0x6fb6a974], xmm0"),
                                    ("cmp", "dword ptr [edx + 0xc], 0")])
anchor("S1.tmr_thunk_kev", 0x6F7C0590, [("mov", "eax, dword ptr [esi]"),
                                        ("mov", "ecx, esi"),
                                        ("push", "0x6fb6a964"),
                                        ("call", "dword ptr [eax + 0xc]"),
                                        ("mov", "eax, 1")])
anchor("S1.tmr_rearm", 0x6F7C0500, [("push", "esi"), ("mov", "esi, ecx"),
                                    ("mov", "ecx, dword ptr [esi + 0x14]"),
                                    ("test", "ecx, ecx"), ("je", "0x6f7c0531"),
                                    ("call", "0x6f057790")])
anchor("S1.tmr_rearm_call", 0x6F7C052C, [("call", "0x6f7c0480")])
anchor("S1.tmr_scalardtor", 0x6F7C0350, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"),
                                         ("mov", "esi, ecx"), ("call", "0x6f7c02e0"),
                                         ("test", "byte ptr [ebp + 8], 1")])
anchor("S1.tmr_scalardtor_free", 0x6F7C0365, [("push", "0"), ("push", "-1"),
                                              ("push", "0x6f950b70"), ("push", "esi"),
                                              ("call", "0x6f1205ce")])

# 1.3 CLoading 槽3 分派（0/1/2 → 推进/预算/完成）
anchor("S1.slot3", 0x6F2D1F00, [("push", "ebp"), ("mov", "ebp, esp"),
                                ("mov", "edx, dword ptr [ebp + 8]"),
                                ("mov", "eax, dword ptr [edx + 8]")])
anchor("S1.slot3_c0", 0x6F2D1F2C, [("mov", "dword ptr [ebp + 8], edx"), ("pop", "ebp"),
                                   ("jmp", "0x6f2da460")])
anchor("S1.slot3_c1", 0x6F2D1F23, [("mov", "dword ptr [ebp + 8], edx"), ("pop", "ebp"),
                                   ("jmp", "0x6f2d58b0")])
anchor("S1.slot3_c2", 0x6F2D1F1A, [("call", "0x6f2cdba0"), ("pop", "ebp"), ("ret", "4")])

# 1.4 槽11 门体与刷新支
anchor("S1.slot11", 0x6F2D82E0, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"),
                                 ("mov", "esi, ecx"), ("cmp", "dword ptr [esi + 0x1e4], 0"),
                                 ("jne", "0x6f2d8301")])
anchor("S1.slot11_refresh", 0x6F2D82EF, [("lea", "ecx, [esi + 0x1d0]"),
                                         ("call", "0x6f30f170"),
                                         ("mov", "ecx, esi"),
                                         ("call", "0x6f2e7960")])
anchor("S1.slot11_fwd", 0x6F2D8301, [("push", "dword ptr [ebp + 0x10]"),
                                     ("movss", "xmm0, dword ptr [ebp + 0xc]"),
                                     ("mov", "ecx, esi"), ("sub", "esp, 8"),
                                     ("movss", "dword ptr [esp + 4], xmm0"),
                                     ("movss", "xmm0, dword ptr [ebp + 8]"),
                                     ("movss", "dword ptr [esp], xmm0"),
                                     ("call", "0x6f0a2300")])

# 1.5 就绪向量双写站：case0 FUN_6f2da460（事件路）
anchor("S1.case0_key", 0x6F2DA46A, [("mov", "edx, dword ptr [eax + 0x10]"),
                                    ("mov", "edi, ecx"),
                                    ("mov", "cl, byte ptr [eax + 0x14]"),
                                    ("mov", "dword ptr [ebp - 4], edi"),
                                    ("call", "0x6f30e020")])
anchor("S1.case0_lookup", 0x6F2DA47A, [("mov", "esi, dword ptr [edi + 0x1d4]"),
                                       ("xor", "edx, edx"), ("mov", "bl, al")])
anchor("S1.case0_dedup", 0x6F2DA488, [("mov", "ecx, dword ptr [edi + 0x1d8]"),
                                      ("mov", "edi, edi"),
                                      ("cmp", "byte ptr [ecx + edx], bl"), ("je", "0x6f2da49a")])
anchor("S1.case0_append", 0x6F2DA503, [("mov", "ecx, dword ptr [edi + 4]"),
                                       ("mov", "edx, dword ptr [edi + 8]"),
                                       ("add", "edx, ecx"), ("inc", "ecx"),
                                       ("mov", "dword ptr [edi + 4], ecx"),
                                       ("mov", "ecx, dword ptr [ebp - 4]"),
                                       ("mov", "byte ptr [edx], bl"),
                                       ("call", "0x6f2e7960")])

# 1.6 轮询路：FUN_6f30f170（TLS 上下文走查→回调 0x6f30eb80）
anchor("S1.poll", 0x6F30F170, [("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 8"),
                               ("push", "esi"), ("mov", "esi, ecx"), ("mov", "ecx, 0xd"),
                               ("call", "0x6f04efb0"), ("lea", "edx, [ebp - 8]"),
                               ("mov", "ecx, 0x6f30eb80"),
                               ("mov", "eax, dword ptr [eax + 0x10]"),
                               ("mov", "eax, dword ptr [eax + 8]"),
                               ("mov", "eax, dword ptr [eax + 0x610]"),
                               ("mov", "dword ptr [ebp - 8], eax"),
                               ("mov", "dword ptr [ebp - 4], esi"), ("call", "0x6f0579b0")])
anchor("S1.poll_cb", 0x6F30EBA8, [("cmp", "ecx, 0x18"), ("jne", "0x6f30ecba"),
                                  ("cmp", "dword ptr [edx + 4], ecx"), ("jne", "0x6f30ecba")])
anchor("S1.poll_append", 0x6F30EC7C, [("mov", "eax, dword ptr [esi + 4]"),
                                      ("mov", "ecx, dword ptr [esi + 8]"),
                                      ("add", "ecx, eax"), ("inc", "eax"),
                                      ("mov", "dword ptr [esi + 4], eax"),
                                      ("mov", "byte ptr [ecx], bl")])
anchor("S1.poll_quant", 0x6F30EC5F, [("call", "0x6f031430")])
anchor("S1.poll_grow", 0x6F30EC77, [("call", "0x6f0355e0")])
anchor("S1.poll_conv", 0x6F30EC24, [("mov", "edx, dword ptr [ebp - 0x2c]"),
                                    ("mov", "cl, byte ptr [ebp - 0x28]"),
                                    ("call", "0x6f30e020")])

# 1.7 事件路：CNetEventPlayerReady 构造/名串/分发臂/观察者注册
chk("S1.evt_vtname", cstr(u32(u32(0x6f98698c - 4) + 0xc) + 8) == ".?AVCNetEventPlayerReady@@",
    "vftable 0x6f98698c RTTI=%s" % cstr(u32(u32(0x6f98698c - 4) + 0xc) + 8))
anchor("S1.evt_key", 0x6F2F7F00, [("mov", "dword ptr [ebp - 0x1c], 0x4009007b"),
                                  ("mov", "dword ptr [ebp - 0x18], 0"),
                                  ("mov", "dword ptr [ebp - 0x24], 0x6f98698c")])
anchor("S1.evt_fields", 0x6F2F7F15, [("mov", "esi, dword ptr [ebp + 8]"),
                                     ("mov", "ecx, esi"),
                                     ("mov", "dword ptr [ebp - 0x14], edx"),
                                     ("lea", "edx, [ebp - 0x10]")])
anchor("S1.evt_fire", 0x6F2F7F7C, [("mov", "ecx, edi"), ("push", "eax"), ("call", "0x6f30ada0")])
chk("S1.evt_name", cstr(0x6f9874fc) == "CNetEventPlayerReady", cstr(0x6f9874fc))
_jt_lo, _jt_hi = 0x6f30acd0, 0x6f30ad94
_jt = [u32(_a) for _a in range(_jt_lo, _jt_hi, 4)]
chk("S1.jt_arm23", _jt[23] == 0x6f30a30a,
    "分发跳表 0x6f30acd0[%d]=0x%08x（frame 0x18 臂；E-0231 班廿一清单未列名帧）" % (23, _jt[23]))
anchor("S1.arm_body", 0x6F30A30A, [("cmp", "dword ptr [esi + 0x2274], 0"),
                                   ("je", "0x6f30a31e"), ("test", "eax, eax"),
                                   ("je", "0x6f30a31e"), ("mov", "eax, 1")])
anchor("S1.arm_call", 0x6F30A346, [("call", "0x6f2f7ed0"), ("jmp", "0x6f30aa8d")])
anchor("S1.reg_ready", 0x6F2E1BB0, [("push", "0"), ("push", "ecx"), ("xor", "edx, edx"),
                                    ("mov", "ecx, 0x4009007b"), ("call", "0x6f30eda0"), ("ret", "")])
anchor("S1.unreg_ready", 0x6F2EFAB0, [("mov", "edx, ecx"), ("mov", "ecx, 0x4009007b"),
                                      ("push", "0"), ("call", "0x6f30fa20"), ("ret", "")])
anchor("S1.reg_start", 0x6F2BD997, [("mov", "edx, 1"),
                                    ("mov", "dword ptr [ebx + 0x1f4], eax"),
                                    ("mov", "ecx, 0x4009007e"), ("call", "0x6f30eda0")])
chk("S1.start_evt_key", hx(0x6F2F7A73, 4) == "7e000940",
    "GameStart 事件构造站 0x6f2f7a40 内 imm 0x4009007e @0x6f2f7a73（E-0231 班廿一 frame 0x1b 臂同体）")
anchor("S1.case1_unreg", 0x6F2D58B9, [("mov", "ecx, 0x4009007e"), ("mov", "edx, esi"),
                                      ("push", "dword ptr [eax + 0x10]"), ("call", "0x6f30fa20")])
anchor("S1.band_call", 0x6F2BD92B, [("call", "0x6f2eb0a0")])
anchor("S1.obsreg_call", 0x6F2BD940, [("call", "0x6f2e1bb0")])

# 1.8 门 +0x1e4 三写站（ctor 清零＋槽55 清零＋槽55 资产路径门）
anchor("S1.gate_w2", 0x6F2BD63B, [("mov", "dword ptr [ebx + 0x1e4], 0")])
anchor("S1.gate_w3a", 0x6F2BD649, [("cmp", "dword ptr [ebp - 0x3e20], 0"),
                                   ("jge", "0x6f2bd65f"),
                                   ("cmp", "byte ptr [ebp - 0x3e1c], 0"),
                                   ("jne", "0x6f2bd65f"), ("xor", "eax, eax")])
anchor("S1.gate_w3b", 0x6F2BD664, [("mov", "dword ptr [ebx + 0x1e4], eax")])
anchor("S1.gate_query", 0x6F2BD62E, [("lea", "edx, [ebp - 0x4268]"),
                                     ("mov", "ecx, edi"), ("call", "0x6f76e060")])
anchor("S1.band_gate", 0x6F2BD879, [("test", "eax, eax"), ("je", "0x6f2bd88d"),
                                    ("mov", "edi, dword ptr [ebp - 0x808]"),
                                    ("shr", "edi, 9"), ("not", "edi"), ("and", "edi, 1")])
anchor("S1.band_gate0", 0x6F2BD88D, [("xor", "edi, edi")])
chk("S1.gtf_offset", 0x8a8 - 0x808 == 0xa0, "stat 基=ebp-0x8a8，门读站=ebp-0x808 ⇒ +0xa0=game_type_flags（E-0331 Q10b）")

# 1.9 行带构造体 FUN_6f2eb0a0 关键站
anchor("S1.band_host", 0x6F2EB0B9, [("mov", "ecx, dword ptr [0x6fbe4238]"),
                                    ("push", "ebx"), ("push", "esi"),
                                    ("xor", "esi, esi")])
anchor("S1.band_teams", 0x6F2EB0C9, [("mov", "ebx, dword ptr [ecx + 0x9c]"),
                                     ("mov", "dword ptr [ebp - 0xb4], 0")])
anchor("S1.band_tent", 0x6F2EB0E0, [("mov", "ecx, dword ptr [ecx + 0xa0]"),
                                    ("add", "ecx, edi"), ("call", "0x6f1c8400")])
anchor("S1.band_obs1", 0x6F2EB12C, [("lea", "ecx, [edi + 0xf0]"), ("call", "0x6f039860")])
anchor("S1.band_state", 0x6F2EB141, [("cmp", "dword ptr [edi + 0x270], 1"),
                                     ("jne", "0x6f2eb14b"), ("inc", "ebx")])
anchor("S1.band_flag", 0x6F2EB15D, [("cmp", "ebx, edi"), ("jne", "0x6f2eb174"),
                                    ("cmp", "dword ptr [ebp - 0x9c], 1"),
                                    ("mov", "dword ptr [ebp - 0x9c], 0"),
                                    ("jbe", "0x6f2eb17e")])
anchor("S1.band_tf", 0x6F2EB17E, [("push", "0x20"), ("lea", "edx, [ebp - 0x64]")])
chk("S1.band_tfkey", u32(0x6F2EB18D + 1) == 0x6f979fac and cstr(0x6f979fac) == "TEAM_FORMAT",
    "mov ecx,0x6f979fac @0x6f2eb18d")
anchor("S1.band_hdr1", 0x6F2EB2E8, [("call", "0x6f2ddef0")])
chk("S1.band_refkey", u32(0x6F2EB3AB + 1) == 0x6f984f08 and cstr(0x6f984f08) == "COLON_REFEREES",
    "mov ecx,0x6f984f08 @0x6f2eb3ab")
chk("S1.band_obskey", u32(0x6F2EB46D + 1) == 0x6f979f9c and cstr(0x6f979f9c) == "COLON_OBSERVERS",
    "mov ecx,0x6f979f9c @0x6f2eb46d")
anchor("S1.band_hcap", 0x6F2EB4BD, [("mov", "eax, dword ptr [ebp - 0xa0]"),
                                    ("movss", "xmm0, dword ptr [ebp - 0xa4]"),
                                    ("push", "ecx"),
                                    ("movss", "dword ptr [esp], xmm0"),
                                    ("mov", "ecx, dword ptr [eax + 0x1b8]"),
                                    ("add", "ecx, 0xb4"), ("call", "0x6f0bd7c0")])
anchor("S1.band_row", 0x6F2EB321, [("call", "0x6f2ddcc0")])

# 1.10 逐槽填装体 FUN_6f2ddcc0 关键站
anchor("S1.fill_row", 0x6F2DDCF1, [("mov", "ecx, 0x6f97c33c"), ("push", "eax"), ("push", "0"),
                                   ("mov", "edx, dword ptr [edi + 0x1b8]")])
anchor("S1.fill_name", 0x6F2DDD7C, [("call", "0x6f24a890")])
anchor("S1.fill_aigate", 0x6F2DDD83, [("call", "0x6f2877b0"), ("test", "eax, eax"),
                                      ("je", "0x6f2dddc2")])
anchor("S1.fill_aipath", 0x6F2DDDA6, [("push", "0x104"), ("lea", "edx, [ebp - 0x128]"),
                                      ("lea", "ecx, [ebp - 0x22c]"), ("call", "0x6f154050")])
anchor("S1.fill_gate", 0x6F2DDDE2, [("call", "0x6f249330"), ("test", "eax, eax")])
chk("S1.fill_refkey", u32(0x6F2DDDEB + 1) == 0x6f979ca0 and cstr(0x6f979ca0) == "REFEREE",
    "mov ecx,0x6f979ca0 @0x6f2dddeb（裁判行名键）")
anchor("S1.fill_cell", 0x6F2DDDF2, [("lea", "ecx, [ebx + 0xf0]"), ("call", "0x6f039860"),
                                    ("test", "eax, eax")])
chk("S1.fill_obskey", u32(0x6F2DDE01 + 1) == 0x6f979ca8 and cstr(0x6f979ca8) == "OBSERVER",
    "mov ecx,0x6f979ca8 @0x6f2dde01（观察者行名键）")
anchor("S1.fill_race", 0x6F2DDE1D, [("mov", "eax, dword ptr [ebx + 0x25c]"),
                                    ("mov", "ecx, esi"), ("and", "eax, 0xffffffbf"),
                                    ("push", "eax"), ("call", "0x6f2e8a40")])
anchor("S1.fill_color", 0x6F2DDE2E, [("mov", "ecx, dword ptr [ebp - 0x230]"),
                                     ("call", "0x6f3266a0"), ("push", "eax"),
                                     ("mov", "ecx, esi"), ("call", "0x6f2e88c0")])
anchor("S1.fill_ready", 0x6F2DDE41, [("cmp", "dword ptr [ebx + 0x268], 1"),
                                     ("jne", "0x6f2dde53"), ("push", "1"),
                                     ("mov", "ecx, esi"), ("call", "0x6f2e8b10")])
anchor("S1.fill_anchor", 0x6F2DDE93, [("call", "0x6f0bd8a0")])
anchor("S1.fill_height", 0x6F2DDE98, [("mov", "eax, dword ptr [esi + 0xb4]"),
                                      ("lea", "ecx, [esi + 0xb4]"),
                                      ("mov", "eax, dword ptr [eax + 0x1c]"),
                                      ("call", "eax")])
anchor("S1.fill_dedup", 0x6F2DA488, [("mov", "ecx, dword ptr [edi + 0x1d8]"),
                                     ("mov", "edi, edi"),
                                     ("cmp", "byte ptr [ecx + edx], bl")])
chk("S1.fill_gap", hx(0x6F986360, 4) == "8fc2f53a",
    "0x6f986360=0x3af5c28f=0.001875（行间距常量）")

# 1.11 标题行发射体 FUN_6f2ddef0 关键站（字高源/无 0.001875）
anchor("S1.hdr_alloc", 0x6F2DDEFE, [("call", "0x6f0a9560")])
chk("S1.hdr_fhbase", u32(0x6fb68fb8) == 0x6f97b4b8 and cstr(0x6f97b4b8) == "FontHeights",
    "mov ecx,[0x6fb68fb8] ⇒ FontHeights 基键")
chk("S1.hdr_fhkey", u32(0x6F2DDF09 + 1) == 0x6f984f18 and cstr(0x6f984f18) == "LoadingTeamHeader",
    "mov edx,0x6f984f18 @0x6f2ddf09")
anchor("S1.hdr_color", 0x6F2DDF22, [("xor", "edx, edx"), ("mov", "ecx, 0x6f97756c"),
                                    ("movss", "dword ptr [esp], xmm0"),
                                    ("call", "0x6f324ad0")])
chk("S1.hdr_master", cstr(0x6f97756c) == "MasterFont", "MasterFont 色基键")
anchor("S1.hdr_settext", 0x6F2DDF6B, [("call", "0x6f0aa130")])
anchor("S1.hdr_nogap", 0x6F2DDFB5, [("call", "eax")])
_body_hex = hx(0x6F2DDEF0, 0xED)
chk("S1.hdr_no18175", struct.pack("<I", 0x6f986360) not in bb(0x6F2DDEF0, 0xED),
    "FUN_6f2ddef0 体 0xED 字节内零 0x6f986360（0.001875）引用——标题行无行间距扣减")
anchor("S1.hdr_yacc", 0x6F2DDFBB, [("mov", "eax, dword ptr [ebp + 0x10]"),
                                   ("fstp", "dword ptr [ebp + 8]"),
                                   ("subss", "xmm0, dword ptr [ebp + 8]"),
                                   ("movss", "dword ptr [edi], xmm0"),
                                   ("movss", "xmm0, dword ptr [eax]"),
                                   ("addss", "xmm0, dword ptr [ebp + 8]"),
                                   ("pop", "edi"), ("pop", "esi"),
                                   ("movss", "dword ptr [eax], xmm0")])

# 1.12 布局次表槽7＝高度度量体（行帧/标题帧/容器三类对表）
_LVTS = {"CFrame": (0x6f95a848, 0x6f0bce40, 0x6f0bcdf0),
         "CLoadingPlayerSlot": (0x6f983658, 0x6f0bce40, 0x6f0bcdf0),
         "CHighlightFrame": (0x6f95aebc, 0x6f0bce40, 0x6f0bcdf0),
         "CLoading": (0x6f9837b8, 0x6f0bce40, 0x6f0bcdf0),
         "CTextFrame": (0x6f95b164, 0x6f0a9b80, 0x6f0a9770)}
for _nm, (_vt, _w, _h) in _LVTS.items():
    chk("S1.lvt_%s" % _nm, u32(_vt + 6 * 4) == _w and u32(_vt + 7 * 4) == _h,
        "%s 布局次表 slot6=0x%08x slot7=0x%08x" % (_nm, u32(_vt + 6 * 4), u32(_vt + 7 * 4)))
anchor("S1.hgt_get", 0x6F0BCDF0, [("fld", "dword ptr [ecx + 0x60]"),
                                  ("fmul", "dword ptr [ecx + 0x5c]"), ("ret", "")])
anchor("S1.wdt_get", 0x6F0BCE40, [("fld", "dword ptr [ecx + 0x60]"),
                                  ("fmul", "dword ptr [ecx + 0x58]"), ("ret", "")])
anchor("S1.hcap_set", 0x6F0BD7C0, [("push", "ebp"), ("mov", "ebp, esp"),
                                   ("movss", "xmm0, dword ptr [ebp + 8]"),
                                   ("movss", "dword ptr [ecx + 0x5c], xmm0"),
                                   ("mov", "dword ptr [ebp + 8], 0"),
                                   ("pop", "ebp"), ("jmp", "0x6f0bd630")])
anchor("S1.wcap_set", 0x6F0BD960, [("push", "ebp"), ("mov", "ebp, esp"),
                                   ("movss", "xmm0, dword ptr [ebp + 8]"),
                                   ("movss", "dword ptr [ecx + 0x58], xmm0"),
                                   ("mov", "dword ptr [ebp + 8], 0"),
                                   ("pop", "ebp"), ("jmp", "0x6f0bd630")])
anchor("S1.th_settext", 0x6F0A9770, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "ecx"),
                                     ("push", "edi"), ("mov", "edi, ecx"), ("call", "0x6f0bcdf0")])
chk("S1.th_const", hx(0x6F95B198, 4) == "95bfd633", "1e-7f 缺省=0x33d6bf95（E-0315 事实③ 同值）")

# 1.13 种族键跳表＋队色下标
anchor("S1.race_cmp", 0x6F2E8A50, [("mov", "eax, dword ptr [ebp + 8]"),
                                   ("and", "eax, 0xffffffbf"), ("dec", "eax"),
                                   ("push", "esi"), ("mov", "esi, ecx"),
                                   ("cmp", "eax, 0x1f"), ("ja", "0x6f2e8a90")])
_tbl = list(bb(0x6F2E8AD4, 0x20))
_jmp = [u32(0x6f2e8abc + 4 * i) for i in range(6)]
_keyva = {0x6f2e8a74: "HUMAN", 0x6f2e8a7b: "ORC", 0x6f2e8a89: "NIGHT_ELF",
          0x6f2e8a82: "UNDEAD", 0x6f2e8a6d: "RANDOM", 0x6f2e8a90: "UNKNOWN"}
_expect_map = {0: "UNKNOWN", 1: "HUMAN", 2: "ORC", 3: "UNKNOWN", 4: "NIGHT_ELF",
               5: "UNKNOWN", 6: "UNKNOWN", 7: "UNKNOWN", 8: "UNDEAD", 0x24: "UNKNOWN"}
_static_map = {}
for _c in range(0x25):
    _idx = (_c - 1) & 0xFFFFFFFF
    _static_map[_c] = "UNKNOWN" if _idx > 0x1f else _keyva[_jmp[_tbl[_idx]]]
chk("S1.race_map", all(_static_map[c] == v for c, v in _expect_map.items())
    and _static_map[0x20] == "RANDOM",
    "race&~0x40→键静态全表：1→HUMAN 2→ORC 4→NIGHT_ELF 8→UNDEAD 0x20→RANDOM 0/3/5..7/9..0x1f→UNKNOWN")
anchor("S1.color_idx", 0x6F324C90, [("push", "esi"), ("mov", "esi, ecx"),
                                    ("cmp", "esi, 0x10"), ("jb", "0x6f324ca0")])
anchor("S1.color_idx2", 0x6F324CB4, [("mov", "eax, dword ptr [eax + 0x264]"),
                                     ("cmp", "eax, -1"), ("jne", "0x6f324cc1")])
anchor("S1.color_div", 0x6F324CC1, [("xor", "edx, edx"),
                                    ("div", "dword ptr [0x6fbe6184]")])
anchor("S1.color_tbl", 0x6F3266A0, [("call", "0x6f324c90"),
                                    ("mov", "ecx, dword ptr [0x6fbe6194]"),
                                    ("lea", "eax, [ecx + eax*4]"), ("ret", "")])

# 1.14 名字链三体锚
anchor("S1.name_lazy", 0x6F24A8BB, [("push", "0x20"), ("lea", "edx, [ebp - 0x34]"),
                                    ("mov", "ecx, 0x6f972c3c"), ("call", "0x6f090b00")])
chk("S1.name_player", cstr(0x6f972c3c) == "PLAYER" and cstr(0x6f972c44) == " %d",
    "PLAYER 键与 \" %d\" 格式（E-0333 C3 同串）")
anchor("S1.name_ret4", 0x6F24A915, [("ret", "4")])
anchor("S1.name_aimg", 0x6F2877B0, [("mov", "ecx, 0x6fbe4fe8"), ("jmp", "0x6f282080")])
anchor("S1.name_aiq", 0x6F287680, [("push", "ebp"), ("mov", "ebp, esp"),
                                   ("push", "dword ptr [ebp + 8]"), ("push", "edx"),
                                   ("push", "ecx"), ("mov", "ecx, 0x6fbe4fe8"),
                                   ("call", "0x6f280070")])
anchor("S1.name_wq", 0x6F2800A0, [("cmp", "dword ptr [ecx + edi], ebx"),
                                  ("jne", "0x6f2800b3"),
                                  ("test", "byte ptr [ecx + edi + 0x14], 4"),
                                  ("je", "0x6f2800b3"),
                                  ("cmp", "byte ptr [ecx + edi + 0x1c], 0"),
                                  ("jne", "0x6f2800c7")])
anchor("S1.name_base", 0x6F154050, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"),
                                    ("push", "esi"), ("push", "edi"), ("mov", "edi, edx"),
                                    ("mov", "ebx, ecx"), ("mov", "dl, 0x5c"),
                                    ("mov", "byte ptr [edi], 0"),
                                    ("call", "0x6f12067c")])
anchor("S1.name_fit", 0x6F2E8990, [("test", "byte ptr [ecx + 0xb0], 3"), ("jne", "0x6f2e89c0")])
anchor("S1.name_w1", 0x6F2E8999, [("mov", "eax, dword ptr [ecx + 0xb4]"),
                                  ("add", "ecx, 0xb4"),
                                  ("mov", "eax, dword ptr [eax + 0x18]"),
                                  ("call", "eax"), ("fsubr", "dword ptr [0x6f986380]")])
chk("S1.name_w1c", hx(0x6F986380, 4) == "713d3a3e", "Level 隐藏可用宽=0x3e3a3d71=0.181875（0x6f986380）")
chk("S1.name_w2c", hx(0x6F98637C, 4) == "31082c3e", "Level 显示可用宽=0x3e2c0831=0.168（0x6f98637c）")
anchor("S1.name_fit2", 0x6F2E8A08, [("call", "0x6f2a2540")])
anchor("S1.name_set", 0x6F2E8A1A, [("call", "0x6f0aa130")])

# 1.15 等级源与重锚 setter
anchor("S1.lvl_src", 0x6F30DEF7, [("mov", "eax, dword ptr [eax + 0x32]"),
                                  ("mov", "dword ptr [edi], eax"), ("mov", "eax, 1")])
anchor("S1.lvl_tbl", 0x6F30DEDE, [("imul", "ecx, dword ptr [ebp + 8], 0x304"),
                                  ("push", "ebx"), ("add", "ecx, 0x290"),
                                  ("add", "ecx, esi"), ("call", "0x6f30c230")])
anchor("S1.lvl_set", 0x6F2E88EA, [("mov", "ecx, dword ptr [esi + 0x168]"),
                                  ("mov", "eax, dword ptr [ecx]"),
                                  ("je", "0x6f2e8933"),
                                  ("call", "dword ptr [eax + 0xd4]")])
anchor("S1.lvl_int", 0x6F2E88FA, [("push", "dword ptr [ebp + 8]"),
                                  ("mov", "ecx, dword ptr [esi + 0x168]"),
                                  ("call", "0x6f0aa0e0")])
anchor("S1.lvl_reanchor", 0x6F2E8920, [("mov", "dword ptr [esp + 4], 0"),
                                       ("mov", "dword ptr [esp], 0x3b4ccccd"),
                                       ("push", "5")])
chk("S1.lvl_dx", hx(0x6F2E892B, 4) == "cdcc4c3b" and hx(0x6F2E894F, 4) == "a69bc43c",
    "有等级重锚 dx=0x3b4ccccd=0.005（imm @0x6f2e892b）；无等级 dx=0x3cc49ba6=0.025（imm @0x6f2e894f）")
anchor("S1.lvl_hide", 0x6F2E8933, [("call", "dword ptr [eax + 0xd0]")])
anchor("S1.lvl_reanchor2", 0x6F2E894C, [("mov", "dword ptr [esp], 0x3cc49ba6")])
# 1.16 FUN_6f249330 接收者＝玩家记录（本窗两调用站；E-0210 未决⑤勘误候选素材）
anchor("S1.ref_net", 0x6F30E49C, [("mov", "ecx, edi"), ("call", "0x6f249330")])
anchor("S1.ref_band", 0x6F2EB259, [("mov", "ecx, esi"), ("call", "0x6f249330")])
chk("S1.ref_body", insns(0x6F249330, 2) == [("mov", "eax, dword ptr [ecx + 0x2a8]"),
                                            ("ret", "")],
    "getter=[player+0x2a8] 纯读（E-0210 在库体复读）")
p("")

# ---------------------------------------------------------------------------
# 模拟台（uc_emu32）公共装配
from uc_emu32 import Machine  # noqa: E402
import unicorn  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

HOST_MODEL = {}


class Rig:
    """单 Machine ＋全钩子集；§2–§7 共用（钩子读各节合成态字典）。"""

    def __init__(self):
        self.m = Machine(GAME_DLL)
        self.imp_keys = {}
        for dll, nm, slot, thunk in self.m.imports:
            self.imp_keys[nm] = (dll, nm)
        # 引擎分配器三桩（FUN_6f2df750/6f0355e0 真体在 §6/§7 触发）
        def _alloc401(mc, ab):
            return 4, mc.alloc(mc.r32(ab))
        def _free403(mc, ab):
            return 4, 0
        def _realloc405(mc, ab):
            return 5, mc.alloc(mc.r32(ab + 4))   # 旧块内容由真体自拷（5 栈参：old,size,tag,-2,0x10）
        self.m.set_import(self.imp_keys["#401"], _alloc401)
        self.m.set_import(self.imp_keys["#403"], _free403)
        self.m.set_import(self.imp_keys["#405"], _realloc405)
        # —— 合成态 ——
        self.env = self.m.alloc(0x20)          # TLS 0xd env：+0x10 → p；p+8 → session
        self.p1 = self.m.alloc(0x20)
        self.session = self.m.alloc(0x304 * 4 + 0x300)
        self.m.w32(self.env + 0x10, self.p1)
        self.m.w32(self.p1 + 8, self.session)
        self.host = self.m.alloc(0x400)        # host 单例：+0x58 槽表/+0x9c 队数/+0xa0 队表
        self.m.w32(0x6FBE4238, self.host)      # .data 可写：DAT_6fbe4238 = host
        self.m.w32(0x6FBE6184, 0)              # 队色数
        self.m.w32(0x6FBE6194, self.m.alloc(0x80))  # 队色表基（BSS 替身）
        # 玩家记录模型（python 侧）与成员表模型
        self.players = [None] * 12             # addr per slot
        self.members = {}                      # (record_idx, key) -> level/slot byte
        self.cell_flag = {}                    # cell addr -> observer flag
        self.l10n = dict(GS)
        self.cap = {"font": [], "color": [], "settext": [], "setpoint": [], "race": [],
                    "racetext": [], "hl": [], "lvl": [], "name": [], "keys": [],
                    "fmt": [], "heights": [], "levels": [], "paths": [], "rows": [],
                    "ids": []}
        self.names = {}                        # RCString 替身：cell -> cstr ptr
        self.n_alloc = [0]
        self.font_float = [0.0]
        self._install()

    # ---------- 小工具 ----------
    def alloc_str(self, s):
        b = s.encode("utf-8") if any(ord(c) > 127 for c in s) else s.encode("latin-1")
        b += b"\0"
        ptr = self.m.alloc(len(b))
        self.m.w(ptr, b)
        return ptr

    def rcstr(self, va):
        return self.m.r(va, 128).split(b"\0")[0].decode("utf-8", "replace")

    def make_player(self, slot, team=0, state=1, ctrl=0, referee=0, observer=0, race=1):
        rec = self.m.alloc(0x310)
        self.m.w32(rec + 0x30, slot)
        self.m.w32(rec + 0xf0, 0)
        self.m.w32(rec + 0xf8, observer)       # cell+8 观察者旗替身（FUN_6f039860 钩读）
        self.m.w32(rec + 0x25c, race)
        self.m.w32(rec + 0x264, 0xFFFFFFFF)    # 队色覆盖域：缺省 -1（无覆盖）
        self.m.w32(rec + 0x268, ctrl)
        self.m.w32(rec + 0x270, state)
        self.m.w32(rec + 0x278, team)
        self.m.w32(rec + 0x2a8, referee)
        self.players[slot] = rec
        self.m.w32(self.host + 0x58 + slot * 4, rec)
        return rec

    def make_layout(self, height_f32):
        """布局次表指针（frame+0xb4 字段直接存表指针；[表+4]=slot1 已有效守卫、
        [表+0x1c]=slot7 高度度量桩）。"""
        vt = self.m.alloc(0x40)
        ret1 = self.m.alloc(8)
        self.m.w(ret1, b"\xb8\x01\x00\x00\x00\xc3")          # mov eax,1; ret（"已有效"守卫）
        hptr = self.m.alloc(4)
        self.m.wf(hptr, height_f32)
        hstub = self.m.alloc(16)
        self.m.w(hstub, b"\xd9\x05" + struct.pack("<I", hptr) + b"\xc3")  # fld [h]; ret
        self.m.w32(vt + 4, ret1)               # slot1
        self.m.w32(vt + 0x1c, hstub)           # slot7
        return vt

    def make_text_frame(self, height_f32):
        fr = self.m.alloc(0x260)
        self.m.w32(fr + 0xb4, self.make_layout(height_f32))
        bf = self.m.alloc(8)
        self.m.w32(fr + 0x1f0, bf)             # FUN_6f0a93e0 旗域
        return fr

    def make_row_frame(self, height_f32):
        fr = self.m.alloc(0x1a0)
        self.m.w32(fr + 0xb4, self.make_layout(height_f32))
        return fr

    def make_hash_row(self, rec_idx, mask, mapping):
        """record_idx 行泵记录哈希（FUN_6f30e020→6f30c590→6f30c1f0 路；节点+0x36=出参字节）。
        桶式=E-0210 事实② 同构：[rec+0x24]=掩码、[rec+0x1c]=桶组（12B/桶 {0,0,首节点}）、
        节点 {+0 键, +4 次节点(0 止), +0x36 出参}；桶+0 置 0 ⇒ 次节点读 [node+4]。"""
        base = self.session + rec_idx * 0x304 + 0x290
        buckets = self.m.alloc(0x200)
        for k, v in mapping.items():
            node = self.m.alloc(0x40)
            self.m.w32(node + 0, k)
            self.m.w32(node + 0x36, v)
            b = buckets + (mask & k) * 12
            self.m.w32(b + 0, 0)
            self.m.w32(b + 8, node)
        self.m.w32(base + 0x24, mask)
        self.m.w32(base + 0x1c, buckets)
        return base

    def make_member_row(self, rec_idx, mapping):
        """record_idx 行成员分表（FUN_6f30dec0→6f30c230 路）：键<0x80 走 +0x2c/+0x30 表、
        ≥0x80 屏 0x7f 后走 +0x3c/+0x40 表；成员 +0x32=出参字节（等级）。"""
        base = self.session + rec_idx * 0x304 + 0x290
        arr1, arr2 = self.m.alloc(0x100), self.m.alloc(0x100)
        c1, c2 = 0, 0
        for k, v in mapping.items():
            mem = self.m.alloc(0x40)
            self.m.w32(mem + 0x32, v)
            if k < 0x80:
                self.m.w32(arr1 + k * 4, mem)
                c1 = max(c1, k + 1)
            else:
                self.m.w32(arr2 + (k & 0x7f) * 4, mem)
                c2 = max(c2, (k & 0x7f) + 1)
        self.m.w32(base + 0x2c, c1)
        self.m.w32(base + 0x30, arr1)
        self.m.w32(base + 0x3c, c2)
        self.m.w32(base + 0x40, arr2)
        return base

    # ---------- 钩子 ----------
    def _install(self):
        m = self.m

        def hook04efb0(mc, ab):
            return 0, self.env
        m.add_func_hook(0x6F04EFB0, hook04efb0)

        def hook039860(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            return 0, mc.r32(ecx + 8)          # cell+8 观察者旗替身
        m.add_func_hook(0x6F039860, hook039860)

        def hook090b00(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
            key = mc.r(ecx, 64).split(b"\0")[0].decode("latin-1")
            self.cap["keys"].append(key)
            txt = self.l10n.get(key, key)
            b = txt.encode("utf-8") + b"\0"
            if len(b) > mc.r32(ab):
                b = b[:mc.r32(ab) - 1] + b"\0"
            mc.mu.mem_write(edx, b)
            return 1, edx
        m.add_func_hook(0x6F090B00, hook090b00)

        def hook578(mc, ab):
            buf, capn, fmt = mc.r32(ab), mc.r32(ab + 4), mc.r32(ab + 8)
            arg = mc.r32(ab + 0xc)
            f = mc.r(fmt, 64).split(b"\0")[0].decode("utf-8", "replace")  # 缓冲=hook090b00 写的 utf-8
            self.cap["fmt"].append((f, arg))
            out = f.replace("%d", str(arg)).replace("%u", str(arg & 0xFFFFFFFF))
            b = out.encode("utf-8")[:max(capn - 1, 0)] + b"\0"
            mc.mu.mem_write(buf, b)
            return 0, len(out)   # #578=cdecl（真体调用点带 add esp,0x10 自清）
        m.set_import(self.imp_keys["#578"], hook578)

        def hook503(mc, ab):
            dst, src, capn = mc.r32(ab), mc.r32(ab + 4), mc.r32(ab + 8)
            cur = mc.r(dst, 0x100).split(b"\0")[0]
            add = mc.r(src, 0x40).split(b"\0")[0]
            mc.mu.mem_write(dst, (cur + add)[:capn - 1] + b"\0")
            return 3, dst
        m.set_import(self.imp_keys["#503"], hook503)

        def hook0516f0(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            ptr = self.names.get(ecx)
            return 0, ptr if ptr else 0
        m.add_func_hook(0x6F0516F0, hook0516f0)

        def hook051310(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            s = mc.r(mc.r32(ab), 0x40).split(b"\0")[0]
            ptr = self.alloc_str(s.decode("utf-8", "replace"))
            self.names[ecx] = ptr
            self.cap["ids"].append(s.decode("utf-8", "replace"))
            return 1, ptr
        m.add_func_hook(0x6F051310, hook051310)

        def hook02a2f0(mc, ab):
            edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
            key = mc.r(edx, 64).split(b"\0")[0].decode("latin-1")
            self.cap["font"].append(key)
            self.font_float[0] = float(FONT_HEADER) if FONT_HEADER else 0.0
            return 1, self.m.alloc(8)
        m.add_func_hook(0x6F02A2F0, hook02a2f0)

        def hook324ad0(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            key = mc.r(ecx, 64).split(b"\0")[0].decode("latin-1")
            self.cap["color"].append(key)
            return 2, self.m.alloc(8)
        m.add_func_hook(0x6F324AD0, hook324ad0)

        def hook09ce60(mc, ab):
            self.cap["heights"].append(("SetColor", mc.r32(ab)))
            return 1, 1
        m.add_func_hook(0x6F09CE60, hook09ce60)

        def hook0a9e70(mc, ab):
            return 1, 0
        m.add_func_hook(0x6F0A9E70, hook0a9e70)

        def hook0aa130(mc, ab):
            s = mc.r(mc.r32(ab), 0x100).split(b"\0")[0]
            self.cap["settext"].append(s.decode("utf-8", "replace"))
            return 1, 1
        m.add_func_hook(0x6F0AA130, hook0aa130)

        def hook0bd8a0(mc, ab):
            a = mc.r32(ab, 6)
            self.cap["setpoint"].append(tuple(a))
            return 6, 1
        m.add_func_hook(0x6F0BD8A0, hook0bd8a0)

        def hook0bd7c0(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            v = struct.unpack("<f", struct.pack("<I", mc.r32(ab)))[0]
            self.cap["heights"].append(("SetHeight", ecx, v))
            return 1, 0
        m.add_func_hook(0x6F0BD7C0, hook0bd7c0)

        def hook2e88e0(mc, ab):
            self.cap["lvl"].append(mc.r32(ab))
            return 1, 1
        m.add_func_hook(0x6F2E88E0, hook2e88e0)

        def hook2e8970(mc, ab):
            s = mc.r(mc.r32(ab), 0x104).split(b"\0")[0]
            self.cap["name"].append(s.decode("utf-8", "replace"))
            return 1, 1
        m.add_func_hook(0x6F2E8970, hook2e8970)

        def hook2e8a40(mc, ab):
            self.cap["race"].append(mc.r32(ab))
            return 1, 1
        # §6 才挂（§3 需真体跑种族键分派）；见 install_race_capture()
        self.install_race_capture = lambda: m.add_func_hook(0x6F2E8A40, hook2e8a40)

        def hook2e88c0(mc, ab):
            self.cap["ids"].append("color:%08x" % mc.r32(ab))
            return 1, 1
        m.add_func_hook(0x6F2E88C0, hook2e88c0)

        def hook2e8b00(mc, ab):
            s = mc.r(mc.r32(ab), 0x40).split(b"\0")[0]
            self.cap["racetext"].append(s.decode("utf-8", "replace"))
            return 1, 1
        m.add_func_hook(0x6F2E8B00, hook2e8b00)

        def hook2e8b10(mc, ab):
            self.cap["hl"].append(mc.r32(ab))
            return 1, 1
        m.add_func_hook(0x6F2E8B10, hook2e8b10)

        def hook3266a0(mc, ab):
            slot = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            rec = self.players[slot] if slot < 12 else 0
            color = mc.r32(rec + 0x264) if rec else -1
            n = mc.r32(0x6FBE6184)
            idx = (color if (color != 0xFFFFFFFF) else slot) % n if n else 0
            return 0, mc.r32(0x6FBE6194) + idx * 4
        m.add_func_hook(0x6F3266A0, hook3266a0)

        def hook154050(mc, ab):
            ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
            path = mc.r(ecx, 0x104).split(b"\0")[0].decode("latin-1")
            self.cap["paths"].append(path)
            return 1, edx
        m.add_func_hook(0x6F154050, hook154050)

        def hook2877b0(mc, ab):
            return 0, self.ai_mgr
        m.add_func_hook(0x6F2877B0, hook2877b0)

        def hook287680(mc, ab):
            if not self.ai_mgr:
                return 1, 0
            edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
            mc.mu.mem_write(edx, mc.r(self.ai_path, 0x104))   # 真体：脚本路径拷入 edx 缓冲
            return 1, 1
        m.add_func_hook(0x6F287680, hook287680)

        def hook0909c0(mc, ab):
            fr = self.make_row_frame(self.row_h)
            self.cap["rows"].append(fr)
            return 3, fr
        m.add_func_hook(0x6F0909C0, hook0909c0)

        def hook0a9560(mc, ab):
            fr = self.make_text_frame(self.cap_h)
            self.cap["rows"].append(("CaptionFrame", fr))
            return 1, fr
        m.add_func_hook(0x6F0A9560, hook0a9560)

        self.ai_mgr = 0
        self.ai_path = 0
        self.cap_h = f32r(float(FONT_HEADER)) if FONT_HEADER else 0.01
        self.row_h = 0.02

    def reset_state(self, team_count, team_pres, color_n=12):
        m = self.m
        m.w32(self.host + 0x9c, team_count)
        tarr = m.alloc(0x200)
        for i in range(12):
            m.w32(tarr + i * 0x10 + 4, 1 if i < team_pres else 0)
        m.w32(self.host + 0xa0, tarr)
        for i in range(12):
            m.w32(self.host + 0x58 + i * 4, 0)
        self.players = [None] * 12
        self.names = {}
        self.n_alloc[0] = 0
        m.w32(0x6FBE6184, color_n)


def cap_all():
    """全捕获清零（§5 手动清与 §6/§7 cap6 共用全集）。"""
    for _k in ("rows", "lvl", "race", "name", "keys", "racetext", "hl", "setpoint",
               "ids", "fmt", "paths", "heights", "settext", "color", "font"):
        RIG.cap[_k] = []


RIG = Rig()
p("== §2–§7 执行台 ==")
chk("S2.rig", RIG.m.base == 0x6F000000 and len(RIG.m.imports) > 0,
    "Machine base=0x%x 导入=%d（Storm 桩就绪）" % (RIG.m.base, len(RIG.m.imports)))

# ---------------------------------------------------------------------------
# §2 emu FUN_6f30e020（→FUN_6f30c590→FUN_6f30c1f0 泵记录哈希）：网络标识→会话槽号
p("")
p("== §2 emu FUN_6f30e020/6f30c590/6f30c1f0：泵记录哈希（标识字节→槽号，节点+0x36） ==")
RIG.make_hash_row(1, 7, {0: 3, 1: 5, 2: 7})
RIG.make_hash_row(2, 7, {0x81: 9})
_m = RIG.m
_vecs2 = [
    ("QB2-01", 0, 1, 3), ("QB2-02", 1, 1, 5), ("QB2-03", 2, 1, 7),
    ("QB2-04", 3, 1, 0xFF), ("QB2-05", 0x81, 2, 9), ("QB2-06", 0, 2, 0xFF),
    ("QB2-07", 1, 2, 0xFF),
]
for _tag, _key, _ridx, _want in _vecs2:
    _eax, _ = _m.call(0x6F30E020, args=(), ecx=_key, edx=_ridx)
    chk("S2.%s" % _tag, (_eax & 0xFF) == _want,
        "key=%d rec=%d → al=0x%02x（期望 0x%02x；miss=0xff）" % (_key, _ridx, _eax & 0xFF, _want))
# 无会话支：p1+8 置 0 → 0xff
m_r0 = _m.r32(RIG.p1 + 8)
_m.w32(RIG.p1 + 8, 0)
_eax, _ = _m.call(0x6F30E020, args=(), ecx=0, edx=1)
chk("S2.QB2-07-nosession", (_eax & 0xFF) == 0xFF, "session=0 → al=0xff")
_m.w32(RIG.p1 + 8, m_r0)

# ---------------------------------------------------------------------------
# §3 emu FUN_6f2e8a40：种族码→文案键跳表（15 向量）
p("")
p("== §3 emu FUN_6f2e8a40：race&~0x40 键分派 ==")
_sta = {0: "UNKNOWN", 1: "HUMAN", 2: "ORC", 3: "UNKNOWN", 4: "NIGHT_ELF", 5: "UNKNOWN",
        6: "UNKNOWN", 7: "UNKNOWN", 8: "UNDEAD", 9: "UNKNOWN", 0x10: "UNKNOWN",
        0x1F: "UNKNOWN", 0x20: "RANDOM", 0x30: "UNKNOWN", 0x41: "HUMAN", 0x48: "UNDEAD",
        0x60: "RANDOM", 0x24: "UNKNOWN", 0x100: "UNKNOWN"}
_rig = RIG
_frame = _rig.make_text_frame(0.01)
_bad3 = 0
for _code, _key in _sta.items():
    RIG.cap["keys"] = []
    _eax, _ = _m.call(0x6F2E8A40, args=(_code,), ecx=_frame)
    _got = RIG.cap["keys"][0] if RIG.cap["keys"] else "?"
    _ok = (_got == _key and GS.get(_got) is not None)
    _bad3 += 0 if _ok else 1
    if not _ok:
        p("      code=0x%02x → %s（期望 %s）" % (_code, _got, _key))
chk("S3.race_vectors", _bad3 == 0, "%d 组码→键全对（含 0x41→HUMAN 位6 屏蔽、0x100→UNKNOWN 越域）" % len(_sta))
# 键值落文案（钩内 l10n 直译）：HUMAN→人族
RIG.cap["racetext"] = []
RIG.cap["keys"] = []
_eax, _ = _m.call(0x6F2E8A40, args=(0x41,), ecx=_frame)
chk("S3.race_text", RIG.cap["racetext"] == ["人族"], "code 0x41 → %r" % RIG.cap["racetext"])

# ---------------------------------------------------------------------------
# §4 emu FUN_6f324c90：队色下标（[player+0x264] 覆盖/槽号 % 队色数）
p("")
p("== §4 emu FUN_6f324c90：队色下标 ==")
_m.w32(0x6FBE6184, 4)
_p0 = RIG.make_player(0)
_vecs4 = [
    ("QB4-01", 0, -1, 0), ("QB4-02", 5, -1, 1), ("QB4-03", 0, 2, 2),
    ("QB4-04", 3, 7, 3), ("QB4-05", 0x10, -1, 3), ("QB4-06", 0x11, -1, 3),
]
_bad4 = 0
for _tag, _slot, _col, _want in _vecs4:
    _rec = RIG.players[0]
    _m.w32(_rec + 0x264, _col & 0xFFFFFFFF)
    _eax, _ = _m.call(0x6F324C90, args=(), ecx=_slot)
    _got = _eax & 0xFFFFFFFF
    if _got != _want:
        _bad4 += 1
        p("      slot=%d color=%d → %d（期望 %d）" % (_slot, _col, _got, _want))
chk("S4.color_vectors", _bad4 == 0, "6 组下标向量全对（覆盖=+0x264≠-1 优先；≥0x10→count-1；%count）")
_m.w32(_rec + 0x264, 0xFFFFFFFF)

# ---------------------------------------------------------------------------
# §5 emu FUN_6f2ddef0：标题行发射体（真字节：字体链/设色/内缩/SetText/锚/高度推进）
p("")
p("== §5 emu FUN_6f2ddef0：标题行发射体（LoadingTeamHeader 字高=%s） ==" % FONT_HEADER)
_r5 = RIG
_cl5 = _m.alloc(0x200)
_ctn5 = _m.alloc(0x100)
_vt5 = _rig.make_layout(0.05)
_m.w32(_ctn5 + 0xb4, _vt5)
_m.w32(_cl5 + 0x1b8, _ctn5)
_y5, _acc5 = _m.alloc(4), _m.alloc(4)
_y0, _a0 = 0.5, 0.125
_m.wf(_y5, _y0)
_m.wf(_acc5, _a0)
_cap5 = _rig.alloc_str("队伍1")
cap_all()
_eax, _ = _m.call(0x6F2DDEF0, args=(_cap5, _y5, _acc5), ecx=_cl5)
chk("S5.font", RIG.cap["font"] == ["LoadingTeamHeader"],
    "FUN_6f02a2f0(FontHeights, LoadingTeamHeader, cap0) 捕获")
chk("S5.color", RIG.cap["color"] == ["MasterFont"], "FUN_6f324ad0(MasterFont) 色基捕获")
chk("S5.settext", RIG.cap["settext"] == ["队伍1"], "SetText 文本=%r" % RIG.cap["settext"])
_sp = RIG.cap["setpoint"][0]
chk("S5.setpoint", _sp[0] == 0 and _sp[1] == _ctn5 + 0xb4 and _sp[2] == 0 and _sp[3] == 0
    and struct.unpack("<f", struct.pack("<I", _sp[4]))[0] == _y0 and _sp[5] == 1,
    "SetPoint(0, 容器帧+0xb4, 0, 0, y=%s, 1)（相对锚=容器布局域址）" % struct.unpack("<f", struct.pack("<I", _sp[4]))[0])
_y1 = struct.unpack("<f", _m.r(_y5, 4))[0]
_a1 = struct.unpack("<f", _m.r(_acc5, 4))[0]
_h = f32r(float(FONT_HEADER))
chk("S5.yacc", _y1 == f32r(_y0 - _h) and _a1 == f32r(_a0 + _h),
    "y: %s→%s（−%s）；acc: %s→%s（+%s）——无 0.001875 扣减" % (_y0, _y1, _h, _a0, _a1, _h))
_fr5 = [v for k, v in RIG.cap["rows"] if k == "CaptionFrame"][-1]
chk("S5.insets", _m.r32(_fr5 + 0x200) == 0xFF000000
    and _m.r32(_fr5 + 0x210) == 0x3A83126F and _m.r32(_fr5 + 0x214) == 0xBA83126F,
    "ARGB=ff000000，内缩 {+0.001, −0.001}（0x3a83126f/0xba83126f，FUN_6f0a9390 真体写站）")
chk("S5.flags", _m.r32(_m.r32(_fr5 + 0x1f0)) == 0xC,
    "文本旗域=[+0x1f0]→位域=0xC（FUN_6f0a93e0(8)‖(4) 真体）")

# ---------------------------------------------------------------------------
# §6 emu FUN_6f2ddcc0：逐槽填装体（真字节：行创建/名字链/分档支/锚/推进/就绪高亮）
p("")
p("== §6 emu FUN_6f2ddcc0：逐槽填装（行高桩 0.02f，间距 0.001875） ==")
RIG.install_race_capture()          # §3 已用真体跑完种族键分派，此处起换捕获钩
RIG.row_h = 0.02


def band_synth():
    b = _m.alloc(0x200)
    ctn = _m.alloc(0x100)
    _m.w32(ctn + 0xb4, RIG.make_layout(0.05))
    _m.w32(b + 0x1b8, ctn)
    return b, ctn


def cap6():
    cap_all()


_y6, _ac6 = _m.alloc(4), _m.alloc(4)
_D = f32r(0.02 - 0.001875)

# 6a 普通行：懒名+种族+队色+锚+推进；无高亮
_b6, _lay6 = band_synth()
_p6 = RIG.make_player(0, race=0x41)
RIG.make_member_row(0, {0: 3})
cap6()
_m.wf(_y6, 0.5)
_m.wf(_ac6, 0.1)
_eax, _ = _m.call(0x6F2DDCC0, args=(_p6, _y6, _ac6, 5), ecx=_b6)
_row6 = RIG.cap["rows"][0]
chk("S6a.push", _m.r32(_b6 + 0x1c0) == 1 and _m.r32(_m.r32(_b6 + 0x1c4)) == _row6,
    "push_back：count=1，arr[0]=行帧（FUN_6f0909c0 钩造）")
chk("S6a.id", _m.r32(_row6 + 0x178) == 0, "[行+0x178]=槽记录+0x30 玩家 id=0")
chk("S6a.lvl", RIG.cap["lvl"] == [5], "Level setter 接 param4=5")
chk("S6a.race", RIG.cap["race"] == [0x01], "race=(+0x25c=0x41)&~0x40=1 → 键跳表码 1(HUMAN)")
chk("S6a.name", RIG.cap["name"] == ["玩家 1"], "懒名=PLAYER+\" %%d\" → %r" % RIG.cap["name"])
chk("S6a.keys", RIG.cap["keys"] == ["PLAYER"], "键流=%r" % RIG.cap["keys"])
chk("S6a.anchor", RIG.cap["setpoint"][0][:4] == (0, _lay6 + 0xb4, 0, 0)
    and RIG.cap["setpoint"][0][5] == 1
    and struct.unpack("<f", struct.pack("<I", RIG.cap["setpoint"][0][4]))[0] == 0.5,
    "SetPoint(0, 容器帧+0xb4, 0, 0, y, 1)")
_y1 = struct.unpack("<f", _m.r(_y6, 4))[0]
_a1 = struct.unpack("<f", _m.r(_ac6, 4))[0]
chk("S6a.yacc", _y1 == f32r(0.5 - _D) and _a1 == f32r(0.1 + _D),
    "y−=(h−0.001875)=%s；acc+=(h−0.001875)（真体 SSE 算术）" % _D)
chk("S6a.hl", RIG.cap["hl"] == [], "+0x268=0 → 无就绪高亮")

# 6b 建时即就绪：+0x268==1 → FUN_6f2e8b10(1)
_b6b, _ = band_synth()
_p6b = RIG.make_player(0, race=1)
_m.w32(_p6b + 0x268, 1)
RIG.make_member_row(0, {0: 2})
cap6()
_eax, _ = _m.call(0x6F2DDCC0, args=(_p6b, _y6, _ac6, 1), ecx=_b6b)
chk("S6b.hl", RIG.cap["hl"] == [1], "+0x268==1 → FUN_6f2e8b10(1) 建时置显")

# 6c 裁判支：+0x2a8!=0 → REFEREE 键行名；种族/队色支不走
_b6c, _ = band_synth()
_p6c = RIG.make_player(0, referee=1)
cap6()
_eax, _ = _m.call(0x6F2DDCC0, args=(_p6c, _y6, _ac6, 0), ecx=_b6c)
chk("S6c.ref", RIG.cap["keys"][-1] == "REFEREE" and RIG.cap["racetext"] == ["裁判"],
    "裁判行名键 REFEREE → %r；race 捕获=%r" % (RIG.cap["racetext"], RIG.cap["race"]))

# 6d 观察者支：cell!=0 → OBSERVER 键行名
_b6d, _ = band_synth()
_p6d = RIG.make_player(0, observer=1)
cap6()
_eax, _ = _m.call(0x6F2DDCC0, args=(_p6d, _y6, _ac6, 0), ecx=_b6d)
chk("S6d.obs", RIG.cap["keys"][-1] == "OBSERVER" and RIG.cap["racetext"] == ["观看者"],
    "观察者行名键 OBSERVER → %r" % RIG.cap["racetext"])

# 6e AI 路径支：管理器在 ∧ 脚本档查得 → FUN_6f154050(路径, cap0x104)，名字源切本地缓冲
_b6e, _ = band_synth()
_p6e = RIG.make_player(0)
RIG.ai_mgr = 1
RIG.ai_path = RIG.alloc_str("Maps\\AI\\imple.ai")
cap6()
_eax, _ = _m.call(0x6F2DDCC0, args=(_p6e, _y6, _ac6, 0), ecx=_b6e)
chk("S6e.ai", RIG.cap["paths"] == ["Maps\\AI\\imple.ai"] and RIG.cap["name"] == [""],
    "AI 名=脚本路径取基名（FUN_6f154050 真语义=E-0319 C31；钩内不填值，捕获路径与源切换）")
RIG.ai_mgr = 0

# ---------------------------------------------------------------------------
# §7 emu FUN_6f2eb0a0：带构造全链（分档旗/三趟/标题行/高度重设）
p("")
p("== §7 emu FUN_6f2eb0a0：玩家槽带构造（旗/三趟/标题行/容器高） ==")
CAP_H = f32r(float(FONT_HEADER))
RH_NET = f32r(0.02 - 0.001875)


def run_band(name, team_count, team_pres, players, member_lvls, ai=(0, None)):
    """players=[(slot, {..}), ...]；返回捕获。独立期望由各场景字面给出。"""
    RIG.reset_state(team_count, team_pres)
    for slot, kw in players:
        RIG.make_player(slot, **kw)
    RIG.make_member_row(0, member_lvls)
    RIG.ai_mgr, RIG.ai_path = ai[0], (RIG.alloc_str(ai[1]) if ai[1] else 0)
    b, ctn = band_synth()
    cap6()
    RIG.m.import_log = []
    _y, _ac = _m.alloc(4), _m.alloc(4)
    _m.wf(_y, 0.0)
    _m.wf(_ac, 0.0)
    _eax, _ = _m.call(0x6F2EB0A0, args=(), ecx=b)
    frames = [r for r in RIG.cap["rows"] if not isinstance(r, tuple)]
    row_ids = [_m.r32(f + 0x178) for f in frames]
    arr = _m.r32(b + 0x1c4)
    arrv = [_m.r32(arr + 4 * i) for i in range(_m.r32(b + 0x1c0))]
    return {"band": b, "ctn": ctn, "rows": row_ids, "frames": frames, "arr": arrv,
            "count": _m.r32(b + 0x1c0), "settext": list(RIG.cap["settext"]),
            "keys": list(RIG.cap["keys"]), "fmt": list(RIG.cap["fmt"]),
            "racetext": list(RIG.cap["racetext"]), "race": list(RIG.cap["race"]),
            "hl": list(RIG.cap["hl"]), "lvl": list(RIG.cap["lvl"]),
            "paths": list(RIG.cap["paths"]), "name": list(RIG.cap["name"]),
            "heights": list(RIG.cap["heights"]), "imp": list(RIG.m.import_log)}


def acc_height(caps, rows):
    acc = 0.0
    for _ in range(caps):
        acc = f32r(acc + CAP_H)
    for _ in rows:
        acc = f32r(acc + RH_NET)
    return acc


def chk_band(tag, got, rows, settext, fmts, keys, racetext, height, lvl=None, hl=None,
             race=None, paths=None):
    ok = True
    def C(cond, sub, note=""):
        nonlocal ok
        if not cond:
            ok = False
            p("      [%s] %s：%r" % (tag, sub, note))
    C(got["count"] == len(rows), "count", got["count"])
    C(got["rows"] == rows, "rows", got["rows"])
    C(all(f == a for f, a in zip(got["frames"], got["arr"])) and len(got["arr"]) == len(rows),
      "arr==frames", got["arr"])
    C(got["settext"] == settext, "settext", got["settext"])
    C(got["fmt"] == fmts, "fmt", got["fmt"])
    C(got["keys"] == keys, "keys", got["keys"])
    C(got["racetext"] == racetext, "racetext", got["racetext"])
    if lvl is not None:
        C(got["lvl"] == lvl, "lvl", got["lvl"])
    if hl is not None:
        C(got["hl"] == hl, "hl", got["hl"])
    if race is not None:
        C(got["race"] == race, "race", got["race"])
    if paths is not None:
        C(got["paths"] == paths, "paths", got["paths"])
    hcap = [h[2] for h in got["heights"] if h[0] == "SetHeight"]
    laycap = [h[1] for h in got["heights"] if h[0] == "SetHeight"]
    C(len(hcap) == 1 and laycap[0] == got["ctn"] + 0xb4, "height receiver", got["heights"])
    C(bool(hcap) and hcap[0] == height, "height", hcap)
    chk("S7.%s" % tag, ok, "rows=%r settext=%r height=%s" % (got["rows"], got["settext"],
        hcap[0] if hcap else None))


# S1 单人单队：旗=0，无标题行（懒名 %d 格式化每行一次；TEAM_FORMAT 模板装载在旗判定之前）
_g = run_band("S1", 1, 1, [(0, dict(team=0))], {0: 3})
chk_band("S1", _g, [0], [], [(" %d", 1)], ["TEAM_FORMAT", "PLAYER"], [],
         acc_height(0, [0]), lvl=[3], race=[1])

# S2 两队各一人：旗=0
_g = run_band("S2", 2, 2, [(0, dict(team=0)), (1, dict(team=1))], {0: 3, 1: 4})
chk_band("S2", _g, [0, 1], [], [(" %d", 1), (" %d", 2)],
         ["TEAM_FORMAT", "PLAYER", "PLAYER"], [], acc_height(0, [0, 1]),
         lvl=[3, 4], race=[1, 1])

# S3 两观察者：旗=1（观察者>1）→ 队伍标题＋观看者标题（标题先于该趟行发射）
_g = run_band("S3", 1, 1, [(0, dict(team=0)), (1, dict(team=0, observer=1)),
                           (2, dict(team=0, observer=1))], {0: 3, 1: 4, 2: 5})
chk_band("S3", _g, [0, 1, 2], ["队伍1", "观看者："],
         [("队伍%d", 1), (" %d", 1), (" %d", 2), (" %d", 3)],
         ["TEAM_FORMAT", "PLAYER", "COLON_OBSERVERS", "PLAYER", "OBSERVER", "PLAYER", "OBSERVER"],
         ["观看者", "观看者"], acc_height(2, [0, 1, 2]), lvl=[3, 0, 0], race=[1])

# S4 裁判局：旗=1（2 人≠1 队）→ 队伍标题＋裁判标题＋裁判行名（裁判趟不查等级，param4=栈残 0）
_g = run_band("S4", 1, 1, [(0, dict(team=0)), (1, dict(team=0, referee=1))], {0: 3, 1: 4})
chk_band("S4", _g, [0, 1], ["队伍1", "裁判："],
         [("队伍%d", 1), (" %d", 1), (" %d", 2)],
         ["TEAM_FORMAT", "PLAYER", "COLON_REFEREES", "PLAYER", "REFEREE"], ["裁判"],
         acc_height(2, [0, 1]), lvl=[3, 0])

# S5 异队多人：旗=1（3 人≠2 队）→ 两队标题
_g = run_band("S5", 2, 2, [(0, dict(team=0)), (1, dict(team=1)), (2, dict(team=1))],
              {0: 3, 1: 4, 2: 5})
chk_band("S5", _g, [0, 1, 2], ["队伍1", "队伍2"],
         [("队伍%d", 1), (" %d", 1), ("队伍%d", 2), (" %d", 2), (" %d", 3)],
         ["TEAM_FORMAT", "PLAYER", "PLAYER", "PLAYER"], [], acc_height(2, [0, 1, 2]))

# S6 建时即就绪：+0x268==1 → 高亮置显
_g = run_band("S6", 1, 1, [(0, dict(team=0, ctrl=1))], {0: 3})
chk_band("S6", _g, [0], [], [(" %d", 1)], ["TEAM_FORMAT", "PLAYER"], [],
         acc_height(0, [0]), hl=[1])

# S7 AI 脚本名：管理器在+路径查得 → 路径捕获
_g = run_band("S7", 1, 1, [(0, dict(team=0))], {0: 3}, ai=(1, "Maps\\AI\\imple.ai"))
chk_band("S7", _g, [0], [], [(" %d", 1)], ["TEAM_FORMAT", "PLAYER"], [],
         acc_height(0, [0]), paths=["Maps\\AI\\imple.ai"])

# S8 reserve 原语：首建触发 FUN_6f2df750（Storm!#405 realloc 桩恰一站）
_s8 = [k for k, _, _ in _g["imp"] if k[1] == "#405"]
chk("S7.S8_reserve", len(_s8) >= 1 and _g["count"] == 1,
    "扩容桩触发 %d 次（count+0xc 预留）；import_log=%r" % (len(_s8), _g["imp"][:4]))
p("")
p("== 断言合计 ==")
p("PASS=%d FAIL=%d" % (STATE["pass"], STATE["fail"]))
p("")
p("## 承接注记")
p("- 模拟桩边界：行帧/标题帧高度＝布局次表 slot7 替身（0.02f/FontHeights[LoadingTeamHeader]），")
p("  行帧行创建 FUN_6f0909c0、本地化查表 FUN_6f090b00（真键→生效语料直译）、观察者格 FUN_6f039860")
p("  （cell+8 替身）为钩承载；被测体（FUN_6f30e020/6f30c230/6f2e8a40/6f324c90/6f2ddef0/")
p("  6f2ddcc0/6f2eb0a0/6f24a890/6f30dec0/6f2df750/6f2afc10/6f0a9390/6f0a93e0/6f0bd630）全部真字节。")
p("- 桩参数化高度为 §5/§6/§7 推进算术的输入，非期望值来源；期望值由各场景字面＋f32 逐步累加独立给出。")
p("- 运行期沿留（本探针不改）：事件观察者路与槽11 轮询路在真机的实际触发序；标题行字高运行期值")
p("  （FontHeights[LoadingTeamHeader] 语料值已入 §0，真机渲染值归 harness）；FUN_6f76e060 体")
p("  （自定义装载屏路径来源，E-0165 沿留继）。")

# ---------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    text = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(text)
            print("FAIL=%d —— 摘要未写入" % STATE["fail"])
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written %s  PASS=%d FAIL=%d" % (SUMMARY_OUT, STATE["pass"], STATE["fail"]))
        return 0
    print(text)
    print("PASS=%d FAIL=%d" % (STATE["pass"], STATE["fail"]))
    if args.check:
        with open(SUMMARY_OUT, encoding="utf-8") as f:
            old = f.read()
        print("check: %s" % ("identical" if old == text else "DIFFERS"))
        return 0 if old == text else 1
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
