#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""STORM-590-EV 主探针（storm 线纯取证窗 2026-12-17/18；路由＝render worldrender 台账 R154 沿留③
「Ordinal_590 返回值语义全谱＝按需（Storm 域）」现取；E-0221 域窗增补）：Storm.dll 序号 590 导出体级
返回值语义闭形＋调用面返回值语义全谱＝三模块（Game.dll/War3.exe/Storm.dll）调用站全通道普查与逐站
消费类标（载存跟踪事件引擎，窗口内线性消费事件记录）。
  S0 身份（War3.exe/Game.dll/Storm.dll 三哈希门）；
  S1 导入/导出链复验（Storm!#590→0x1503aad0；Game.dll IAT 0x6f94e6c0/thunk 0x6f120694 字节；
     War3.exe Storm 导入面含 #590→IAT 0x45c430/stub 0x456d5a 字节；FF15/FF25/E9/imm32 全通道）；
  S2 返回值载体闭形（核尾 mov eax,edi 钉＋Storm!590 尾段零 eax 触碰＋__security_check_cookie
     0x1503eee8 零 eax 写＋fail 支 0x1503ed11 首窗＋NULL 参无门字节事实＝单值无状态编码闭）；
  S3 Storm.dll 内部四站（0x15024e0c/0x15025878/0x1503a15c/0x1503e6af）目标/实参/消费窗类标
     ＋E-0221 增补④ c_init prose 勘正机器基础（四站目标全＝导出 0x1503aad0）；
  S4 Game.dll 调用面全谱（E8 站恰 301＝E-0149「全库 301 哈希用户」对合；逐站窗口事件与主类标＋
     类分布聚合；既档 join 钉：0x6f332a98〔E-0134 §⑤〕/0x6f775f9d〔e0302 R141 事实88〕/
     0x6f7769cc〔e0302 R150 CONT-c〕/0x6f07c31d〔e0325 R379③〕/0x6f07a93a+0x6f07a9b7+0x6f07aa2b
     〔E-0221 事实⑤哈希级折叠三站〕/0x6f1f8485〔e0328 L410 JASS StringHash 包装＝哈希作宿主返回
     ＋空参 0 门〕/0x6f17f2e8〔E-0096〕/0x6f078f65+0x6f0790b5〔E-0168〕）；
  S5 War3.exe 调用面（stub 0x456d5a E8 站恰 24；逐站类标＋跨模块 stpl.h 0xad7 intern 模板三形
     tag {0x6f9518fc/0x150438f8/0x45ceb8}）；
  S6 结论＝返回值语义谱陈述（三模块 329 站全哈希值消费·零状态码消费站）。
钉值纪律：期望值机械摘自在档摘要/记录（E-0221 增补④/E-0149/E-0134/e0302 R141/R150/E-0096/
E-0168/e0328 L410/e0325 R379③）与本窗探索实跑（.local/storm-590-ev/ 五轮探索先行）；
零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/。
用法：python -I probe_storm590_retval_spectrum.py [--write]
摘要：evidence/summaries/storm590-retval-spectrum.txt（--write；自检全过才写；无时间戳/无环境值，
双跑同 sha256）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import capstone  # noqa: E402
from parse_e0033_imports import Pe  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "storm590-retval-spectrum.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
STORM = os.path.join(GAME_DIR, "Storm.dll")
GAME = os.path.join(GAME_DIR, "Game.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"  # E-0058

F590 = 0x1503AAD0            # Storm!590（E-0221 事实④/E-0033/EV11 同值）
CORE = 0x1503BA80            # 哈希核（EV11 同址）
IBS = 0x15000000             # Storm.dll image base（EV11 链节）
THUNK = 0x6F120694           # Game.dll Storm!590 import thunk（E-0149/EV11 同值）
IAT_GAME = 0x6F94E6C0        # Game.dll IAT 槽 #590（EV11 §③ 同值）
IAT_WAR3 = 0x45C430          # War3.exe IAT 槽 #590（本窗探索新钉）
STUB_WAR3 = 0x456D5A         # War3.exe jmp 桩（本窗探索新钉）
SECCHK = 0x1503EEE8          # __security_check_cookie（EV11 §① 链节）
GSFAIL = 0x1503ED11          # gs fail 支（本窗探索）
STORM_SITES = [0x15024E0C, 0x15025878, 0x1503A15C, 0x1503E6AF]  # EV11 §④ 既钉复钉
STORM_PUSH = [
    (0x15025875, "ff7508", "push dword ptr [ebp + 8]"),
    (0x1503A15B, "57", "push edi"),
    (0x1503E6AE, "57", "push edi"),
    (0x15024E09, "53", "push ebx"),
]
STORM_HOST_PRO = [
    (0x15025860, "558bec53"), (0x1503A150, "558bec83ec0c"),
    (0x1503E690, "558bec51"), (0x15024E00, "558bec53"),
]
# 核尾（EV11 CORE_TABLE 尾 9 条复钉：c 车 edi→eax）
CORE_TAIL = [
    (0x1503BC69, "33fe", "xor edi, esi"),
    (0x1503BC6B, "8bc7", "mov eax, edi"),
    (0x1503BC6D, "5f", "pop edi"),
    (0x1503BC6E, "5e", "pop esi"),
    (0x1503BC6F, "5b", "pop ebx"),
    (0x1503BC70, "8be5", "mov esp, ebp"),
    (0x1503BC72, "5d", "pop ebp"),
    (0x1503BC73, "c20400", "ret 4"),
    (0x1503BC76, "8bff", "mov edi, edi"),
]
# Storm!590 尾段（EV11 F590_TABLE 尾 9 条复钉：core call 后零 eax 触碰）
F590_TAIL = [
    (0x1503AB37, "e8440f0000", "call 0x1503ba80"),
    (0x1503AB3C, "8b4dfc", "mov ecx, dword ptr [ebp - 4]"),
    (0x1503AB3F, "5f", "pop edi"),
    (0x1503AB40, "33cd", "xor ecx, ebp"),
    (0x1503AB42, "5e", "pop esi"),
    (0x1503AB43, "e8a0430000", "call 0x1503eee8"),
    (0x1503AB48, "8be5", "mov esp, ebp"),
    (0x1503AB4A, "5d", "pop ebp"),
    (0x1503AB4B, "c20400", "ret 4"),
]
# F590 头部读侧两钉（NULL 参无门＝读在测前）
F590_HEAD = [
    (0x1503AAE3, "8b5508", "mov edx, dword ptr [ebp + 8]"),
    (0x1503AAEA, "0fb602", "movzx eax, byte ptr [edx]"),
    (0x1503AAF3, "85c0", "test eax, eax"),
]
# __security_check_cookie 全形（本窗新钉 4 条）
SECCHK_BODY = [
    (0x1503EEE8, "3b0d00970415", "cmp ecx, dword ptr [0x15049700]"),
    (0x1503EEEE, "7502", "jne 0x1503eef2"),
    (0x1503EEF0, "f3c3", "repz ret"),
    (0x1503EEF2, "e91afeffff", "jmp 0x1503ed11"),
]
# JASS StringHash 包装 0x6f1f8470 全形（本窗新钉；e0328 L410 行勘正表既址）
SHWRAPPER = [
    (0x6F1F8470, "55", "push ebp"),
    (0x6F1F8471, "8bec", "mov ebp, esp"),
    (0x6F1F8473, "8b4d08", "mov ecx, dword ptr [ebp + 8]"),
    (0x6F1F8476, "e87592e5ff", "call 0x6f0516f0"),
    (0x6F1F847B, "85c0", "test eax, eax"),
    (0x6F1F847D, "740d", "je 0x6f1f848c"),
    (0x6F1F847F, "803800", "cmp byte ptr [eax], 0"),
    (0x6F1F8482, "7408", "je 0x6f1f848c"),
    (0x6F1F8484, "50", "push eax"),
    (0x6F1F8485, "e80a82f2ff", "call 0x6f120694"),
    (0x6F1F848A, "5d", "pop ebp"),
    (0x6F1F848B, "c3", "ret"),
    (0x6F1F848C, "33c0", "xor eax, eax"),
    (0x6F1F848E, "5d", "pop ebp"),
    (0x6F1F848F, "c3", "ret"),
]
# 既档 join 站（首事件钉：站址→期望前 3 条指令 (bytes, mnemonic+op) 文本前缀）
JOINS = [
    ("E-0134 §⑤ FUN_6f332a80 查询", 0x6F332A98,
     [("8bf8", "mov edi, eax"), ("8bcf", "mov ecx, edi"), ("234b24", "and ecx, dword ptr [ebx + 0x24]")]),
    ("e0302 R141 事实88 句柄登记体 0x6f775f90", 0x6F775F9D,
     [("6a00", "push 0"), ("8bf0", "mov esi, eax"), ("b9d8e5be6f", "mov ecx, 0x6fbee5d8")]),
    ("e0302 R150 CONT-c 死码候选 0x6f7769c0", 0x6F7769CC,
     [("ff7510", "push dword ptr [ebp + 0x10]"), ("8bf0", "mov esi, eax"), ("8bcf", "mov ecx, edi")]),
    ("e0325 R379③ FUN_6f07c2b0 工厂键参", 0x6F07C31D,
     [("8bd7", "mov edx, edi"), ("8bc8", "mov ecx, eax"), ("e865e6ffff", "call 0x6f07a990")]),
    ("E-0221 事实⑤ FUN_6f07a930 站1", 0x6F07A93A,
     [("8bf8", "mov edi, eax"), ("a19c90bb6f", "mov eax, dword ptr [0x6fbb909c]"), ("83f8ff", "cmp eax, -1")]),
    ("E-0221 事实⑤ FUN_6f07a930 站2（哈希级走查）", 0x6F07A9B7,
     [("3bc3", "cmp eax, ebx"), ("750a", "jne 0x6f07a9ca"), ("833cf5ec6e956f00", "cmp dword ptr [esi*8 + 0x6f956eec], 0")]),
    ("E-0221 事实⑤ FUN_6f07a930 站3（派生表哈希级）", 0x6F07AA2B,
     [("3b4718", "cmp eax, dword ptr [edi + 0x18]"), ("7432", "je 0x6f07aa67"), ("46", "inc esi")]),
    ("E-0096 FUN_6f17f2d0 字体缓存键查", 0x6F17F2E8,
     [("8bf8", "mov edi, eax"), ("8bcf", "mov ecx, edi"), ("234b24", "and ecx, dword ptr [ebx + 0x24]")]),
    ("E-0168 FUN_6f078ea0 scope 表1", 0x6F078F65,
     [("8b15408abb6f", "mov edx, dword ptr [0x6fbb8a40]"), ("8bd8", "mov ebx, eax"),
      ("8b3d388abb6f", "mov edi, dword ptr [0x6fbb8a38]")]),
    ("E-0168 FUN_6f078ea0 scope 表2", 0x6F0790B5,
     [("8b15188abb6f", "mov edx, dword ptr [0x6fbb8a18]"), ("8bd8", "mov ebx, eax"),
      ("8b3d108abb6f", "mov edi, dword ptr [0x6fbb8a10]")]),
]
# 跨模块 stpl.h intern 模板 tag（0xad7 释放舞步源路径串 VA）
TAGS = {
    "Game.dll": 0x6F9518FC,    # e0302 R141 既档（0x6f775f90 舞步 push 站）
    "Storm.dll": 0x150438F8,   # 本窗探索（0x15024e0c 站窗 push 站）
    "War3.exe": 0x45CEB8,      # 本窗探索（War3.exe 24 站窗 push 站）
}

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

FAILS = []
LINES = []
NCHECK = [0]


def check(name, ok, detail=""):
    NCHECK[0] += 1
    if not ok:
        FAILS.append("%s :: %s" % (name, detail))
    print("[%s] %s%s" % ("PASS" if ok else "FAIL", name, "" if ok else " :: " + str(detail)))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def w(line):
    LINES.append(line)


def disasm_at(pe, ib, va, nbytes):
    """va 起线性解码至 nbytes 或终止指令；返回 [(addr, bytes_hex, mnemonic, op_str)]。"""
    off = pe.off(va - ib)
    code = pe.data[off:off + nbytes]
    out = []
    for ins in md.disasm(code, va):
        out.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        if ins.mnemonic in ("ret", "jmp"):
            break
    return out


def pin_bytes(pe, ib, va, expect_hex):
    off = pe.off(va - ib)
    got = pe.data[off:off + len(bytes.fromhex(expect_hex))].hex()
    return got == expect_hex, got


def reg_of(op):
    """纯寄存器操作数→寄存器名；否则 None。"""
    t = op.strip()
    if t in ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"):
        return t
    return None


def site_events(pe, ib, site, max_ins=10):
    """call 站后窗口事件引擎：载存集（seen）只增不减；事件按指令序记录；
    停止=jmp/ret/新 call/窗口尽。返回 (events, stopped)；
    event=(kind, text, addr)，kind∈{CARRIER,BUCKET,CMP_HASH,STORE,PUSH_ARG,CALL,FACTORY}。"""
    off = pe.off(site - ib) + 5
    code = pe.data[off:off + 128]
    seen = {"eax"}
    events = []
    stopped = "window"
    ecx_hash = False
    for ins in md.disasm(code, site + 5):
        m = ins.mnemonic
        o = ins.op_str
        if m == "jmp":
            stopped = "jmp"
            break
        if m == "ret":
            stopped = "ret"
            break
        ops = [x.strip() for x in o.split(",")] if o else []
        dst = ops[0] if ops else ""
        src = ops[1] if len(ops) > 1 else ""
        dreg, sreg = reg_of(dst), reg_of(src)
        if m == "mov" and dreg and sreg and sreg in seen:
            if dreg not in seen:
                seen.add(dreg)
                events.append(("CARRIER", "mov %s,%s" % (dst, src), ins.address))
            if dreg == "ecx":
                ecx_hash = True
            continue
        if m == "and" and (dreg in seen or sreg in seen):
            events.append(("BUCKET", "and %s,%s" % (dst, src), ins.address))
            ecx_hash = False
            continue
        if m in ("cmp", "test") and (dreg in seen or sreg in seen):
            events.append(("CMP_HASH", "%s %s,%s" % (m, dst, src), ins.address))
            ecx_hash = False
            continue
        if m == "mov" and dst.startswith("dword ptr [") and sreg in seen:
            events.append(("STORE", "mov %s,%s" % (dst, src), ins.address))
            ecx_hash = False
            continue
        if m == "push":
            if dreg in seen:  # 单操作数指令：操作数在 dst 槽；push 不毁寄存器
                events.append(("PUSH_ARG", "push %s" % dst, ins.address))
            continue
        if m == "call":
            if ecx_hash:
                events.append(("FACTORY", "call %s (ecx=哈希)" % o, ins.address))
            else:
                events.append(("CALL", "call %s" % o, ins.address))
            stopped = "call"
            break
        # 覆写失格：非载存源写入即从 seen 剔除（值不再是无损哈希）
        if dreg and dreg in seen and sreg not in seen:
            seen.discard(dreg)
        if dreg == "ecx":
            ecx_hash = False
        if len(events) >= max_ins:
            stopped = "cap"
            break
    return events, stopped


PRIMARY_ORDER = ("RET_CARRIER", "BUCKET", "CMP_HASH", "FACTORY", "STORE", "PUSH_ARG",
                 "CARRIER_ONLY", "NO_TOUCH")


def primary_tag(events, window):
    if len(window) >= 2 and window[0][2] == "pop" and window[1][2] == "ret":
        return "RET_CARRIER"
    for kind, _t, _a in events:
        if kind in ("BUCKET", "CMP_HASH", "FACTORY", "STORE", "PUSH_ARG"):
            return kind
        if kind == "CARRIER":
            last_carrier = kind
    return "CARRIER_ONLY" if events else "NO_TOUCH"


def tag_of(pe, ib, site):
    win = disasm_at(pe, ib, site + 5, 96)
    events, stopped = site_events(pe, ib, site)
    kinds = [k for k, _t, _a in events]
    tag = primary_tag(events, win)
    if tag == "CARRIER_ONLY" and kinds:
        tag = "CARRIER_ONLY"
    return tag, events, win, stopped


def census_text(pe, ib, textsec, target, thunk_call=False):
    """E8/E9 rel32 → target 站普查（.text）。"""
    _n, tv, ts, tr, trs = textsec
    e8, e9 = [], []
    for i in range(trs - 5):
        b = pe.data[tr + i]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", pe.data, tr + i + 1)[0]
            if ib + tv + i + 5 + rel == target:
                (e8 if b == 0xE8 else e9).append(ib + tv + i)
    return sorted(e8), sorted(e9)


def ff15_ff25(pe, ib, textsec, absaddr):
    """.text 内 FF15/FF25 直接绝对引用计数（含 thunk 自身字节）。"""
    _n, tv, ts, tr, trs = textsec
    c15 = c25 = 0
    for i in range(trs - 6):
        if pe.data[tr + i] == 0xFF and pe.data[tr + i + 1] in (0x15, 0x25):
            if struct.unpack_from("<I", pe.data, tr + i + 2)[0] == absaddr:
                if pe.data[tr + i + 1] == 0x15:
                    c15 += 1
                else:
                    c25 += 1
    return c15, c25


def imm32_raw(pe, value):
    pat = struct.pack("<I", value)
    out = []
    j = pe.data.find(pat)
    while j >= 0:
        out.append(j)
        j = pe.data.find(pat, j + 1)
    return out


def parse_export(pe, ordinal):
    """导出表：返回 ordinal 对应 RVA（无名字）。"""
    dstart, _ = pe.dir(0)
    o = pe.off(dstart)
    (_flg, _tds, _mj, _mn, _name, base, nfuncs, _nnames,
     addr_funcs, _addr_names, _addr_ords) = struct.unpack_from("<IIHHIIIIIII", pe.data, o)
    idx = ordinal - base
    assert 0 <= idx < nfuncs, "ordinal %d out of range (base %d nfuncs %d)" % (ordinal, base, nfuncs)
    return struct.unpack_from("<I", pe.data, pe.off(addr_funcs + 4 * idx))[0]


def parse_ord_import(pe, dll_prefix, ordinal):
    """导入表：返回 (IAT 槽 RVA, hint/name RVA)。"""
    dstart, _ = pe.dir(1)
    o = pe.off(dstart)
    while True:
        oft, _t, _fc, name_rva, fthunk = struct.unpack_from("<IIIII", pe.data, o)
        if oft == 0 and name_rva == 0:
            break
        offn = pe.off(name_rva)
        dll = pe.data[offn:pe.data.index(b"\0", offn)].decode("latin1")
        if dll.lower().startswith(dll_prefix):
            i = 0
            while True:
                v = struct.unpack_from("<I", pe.data, pe.off(fthunk + 4 * i))[0]
                if v == 0:
                    break
                if v & 0x80000000 and (v & 0x7FFFFFFF) == ordinal:
                    return fthunk + 4 * i, v & 0x7FFFFFFF
                i += 1
        o += 20
    return None, None


# War3.exe E8 站恰 24（本窗探索钉表，S1 复跑对拍）
W3_SITES = [
    0x40B1CC, 0x40B358, 0x40E61F, 0x40F6DB, 0x40FADB, 0x410A0C, 0x410A9C,
    0x410B5C, 0x410BC3, 0x410F88, 0x411008, 0x411088, 0x446FBC, 0x44707C,
    0x4474A8, 0x447528, 0x44DC55, 0x44FE8C, 0x44FF4C, 0x450E38, 0x450EB8,
    0x455548, 0x4558AB, 0x456468,
]
# gs fail 支首窗（本窗探索；报告路径不构成正常返回）
GSFAIL_HEAD = [
    (0x1503ED11, "55", "push ebp"),
    (0x1503ED12, "8bec", "mov ebp, esp"),
    (0x1503ED14, "81ec24030000", "sub esp, 0x324"),
    (0x1503ED1A, "6a17", "push 0x17"),
    (0x1503ED1C, "e8a3100000", "call 0x1503fdc4"),
    (0x1503ED21, "85c0", "test eax, eax"),
    (0x1503ED23, "7405", "je 0x1503ed2a"),
    (0x1503ED25, "6a02", "push 2"),
]


def main():
    storm_pe = Pe(STORM)
    game_pe = Pe(GAME)
    war_pe = Pe(WAR3_EXE)
    IBG = game_pe.image_base
    IBW = war_pe.image_base
    storm_text = [x for x in storm_pe.sections if x[0] == ".text"][0]
    game_text = [x for x in game_pe.sections if x[0] == ".text"][0]
    war_text = [x for x in war_pe.sections if x[0] == ".text"][0]

    # ---------------- S0 身份 ----------------
    sha_w = sha256_file(WAR3_EXE)
    sha_g = sha256_file(GAME)
    sha_s = sha256_file(STORM)
    check("s0:war3-sha", sha_w == WAR3_SHA, sha_w)
    check("s0:game-sha", sha_g == GAME_SHA, sha_g)
    check("s0:storm-sha", sha_s == STORM_SHA, sha_s)
    w("STORM-590-EV＝Ordinal_590 返回值语义全谱（storm 线纯取证窗 2026-12-17/18·render 台账 R154 沿留③ 现取·E-0221 域窗增补）")
    w("S0＝三哈希门全过：War3.exe %s…%s／Game.dll %s…%s／Storm.dll %s…%s（与 E-0058/E-0221/EV11 既钉同值）"
      % (sha_w[:8], sha_w[-4:], sha_g[:8], sha_g[-4:], sha_s[:8], sha_s[-4:]))

    # ---------------- S1 导入/导出链复验 ----------------
    rva590 = parse_export(storm_pe, 590)
    check("s1:storm-export-590", rva590 == 0x3AAD0, hex(rva590))
    iat_rva, _ = parse_ord_import(game_pe, "storm", 590)
    check("s1:game-iat-590", iat_rva is not None and IBG + iat_rva == IAT_GAME,
          hex(iat_rva) if iat_rva is not None else "none")
    ok, got = pin_bytes(game_pe, IBG, THUNK, "ff25c0e6946f")
    check("s1:game-thunk-bytes", ok, got)
    iat_rva_w, _ = parse_ord_import(war_pe, "storm", 590)
    check("s1:war3-iat-590", iat_rva_w is not None and IBW + iat_rva_w == IAT_WAR3,
          hex(iat_rva_w) if iat_rva_w is not None else "none")
    ok, got = pin_bytes(war_pe, IBW, STUB_WAR3, "ff2530c44500")
    check("s1:war3-stub-bytes", ok, got)
    # Game.dll 全通道
    g8, g9 = census_text(game_pe, IBG, game_text, THUNK)
    check("s1:game-e8-count", len(g8) == 301, len(g8))
    check("s1:game-e9-zero", g9 == [], g9)
    check("s1:game-imm32-zero", imm32_raw(game_pe, THUNK) == [], "thunk VA 绝对引用非零")
    c15, c25 = ff15_ff25(game_pe, IBG, game_text, IAT_GAME)
    check("s1:game-ff15-zero", c15 == 0, c15)
    check("s1:game-ff25-thunk-self", c25 == 1, c25)
    # War3.exe 全通道
    w8, w9 = census_text(war_pe, IBW, war_text, STUB_WAR3)
    check("s1:war3-e8-count", len(w8) == 24, len(w8))
    check("s1:war3-e8-list", w8 == sorted(W3_SITES), [hex(x) for x in w8])
    check("s1:war3-e9-zero", w9 == [], w9)
    wc15, wc25 = ff15_ff25(war_pe, IBW, war_text, IAT_WAR3)
    check("s1:war3-ff15-zero", wc15 == 0, wc15)
    check("s1:war3-ff25-stub-self", wc25 == 1, wc25)
    wimm = imm32_raw(war_pe, IAT_WAR3)
    check("s1:war3-iat-imm32-1", len(wimm) == 1, [hex(x) for x in wimm])
    # Storm.dll 全通道（EV11 §③④ 复钉）
    s8, s9 = census_text(storm_pe, IBS, storm_text, F590)
    check("s1:storm-e8-four", s8 == sorted(STORM_SITES), [hex(x) for x in s8])
    check("s1:storm-e9-zero", s9 == [], s9)
    check("s1:storm-imm32-zero", imm32_raw(storm_pe, F590) == [] and imm32_raw(storm_pe, CORE) == [],
          "F590/CORE 绝对引用非零")
    core_caller, _ = census_text(storm_pe, IBS, storm_text, CORE)
    check("s1:core-caller-one", core_caller == [0x1503AB37], [hex(x) for x in core_caller])
    w("S1＝导入/导出链复验（EV11 §③ 同值零漂移）＋三模块全通道普查：")
    w("  Storm.dll 导出 #590→RVA 0x3aad0（=0x1503aad0）；Game.dll Storm 导入 #590→IAT 0x6f94e6c0；"
      "thunk 0x6f120694 字节 ff25c0e6946f；War3.exe Storm 导入 #590→IAT 0x45c430（image base 0x400000）；"
      "jmp 桩 0x456d5a 字节 ff2530c44500（War3.exe 走桩呼）。")
    w("  Game.dll：E8→thunk 恰 301（=E-0149「全库 301 哈希用户」通道对合）·E9=0·imm32 绝对引用=0·"
      "FF15 直呼=0·FF25=1（thunk 自身字节）。War3.exe：E8→stub 恰 24·E9=0·FF15=0·FF25=1（桩自身）·"
      "IAT VA 全文件绝对引用恰 1（文件偏移 0x%x＝导入表项自身）。Storm.dll：E8→导出恰四站·E9=0·"
      "F590/CORE imm32=0（EV11 复钉）；核 rel32 唯一站 0x1503ab37（EV11 复钉）。" % wimm[0])

    # ---------------- S2 返回值载体闭形 ----------------
    ok_all = True
    for va, hx, txt in CORE_TAIL:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s2:core-tail-%08x" % va, ok, "%s!=%s" % (got, hx))
        ok_all = ok_all and ok
    for va, hx, txt in F590_TAIL:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s2:f590-tail-%08x" % va, ok, "%s!=%s" % (got, hx))
        ok_all = ok_all and ok
    # 尾段零 eax 写（机械：尾段非 call 指令的目的寄存器无 eax）
    tail_txt = disasm_at(storm_pe, IBS, 0x1503AB3C, 24)
    eax_writes = [t for t in tail_txt if t[2] != "call" and reg_of(t[3].split(",")[0]) == "eax"]
    check("s2:f590-tail-no-eax-write", eax_writes == [], eax_writes)
    for va, hx, txt in SECCHK_BODY:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s2:secchk-%08x" % va, ok, "%s!=%s" % (got, hx))
    sec_txt = disasm_at(storm_pe, IBS, SECCHK, 16)
    sec_eax = [t for t in sec_txt if t[2] != "call" and reg_of(t[3].split(",")[0]) == "eax"]
    check("s2:secchk-no-eax-write", sec_eax == [], sec_eax)
    for va, hx, txt in GSFAIL_HEAD:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s2:gsfail-%08x" % va, ok, "%s!=%s" % (got, hx))
    for va, hx, txt in F590_HEAD:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s2:f590-head-%08x" % va, ok, "%s!=%s" % (got, hx))
    ok, got = pin_bytes(storm_pe, IBS, 0x1503AB2A, "6a00")
    check("s2:c-init-push0", ok, got)
    # 单出口机械证明：全体线性解码，ret 恰 1、jcc/jmp 目标集合闭
    body = []
    off = storm_pe.off(F590 - IBS)
    for ins in md.disasm(storm_pe.data[off:off + (0x1503AB4E - F590)], F590):
        body.append(ins)
    rets = [i for i in body if i.mnemonic == "ret"]
    jtargets = set()
    for ins in body:
        if ins.mnemonic.startswith("j"):
            jtargets.add(int(ins.op_str, 16))
    expect_t = {0x1503AB00, 0x1503AB18, 0x1503AB1E, 0x1503AB29, 0x1503AB2A}
    check("s2:single-ret", len(rets) == 1 and rets[0].address == 0x1503AB4B,
          [(hex(i.address), i.mnemonic) for i in rets])
    check("s2:branch-targets-closed", jtargets == expect_t,
          [hex(x) for x in sorted(jtargets)])
    w("S2＝返回值载体闭形（本窗新钉）：核尾 0x1503bc6b `mov eax,edi`＝返回值＝c 车（EV11 CORE_TABLE 复钉）；"
      "Storm!590 core-call 后尾段（0x1503ab3c..0x1503ab4b）机械零 eax 写（仅 cookie 装载/pop/xor/安全检查/"
      "栈复位）；__security_check_cookie 0x1503eee8 全形 `cmp ecx,[0x15049700]/jne/repz ret/jmp 0x1503ed11`"
      " 零 eax 写，正常返回路径 eax 原样穿检；jne 支 0x1503ed11＝gs 报告路径首窗 `push ebp/…/push 0x17/call "
      "0x1503fdc4/push 2`（不构成正常返回）。⇒ 返回值＝eax 单值、无状态编码。")
    w("  体级单出口机械证明：0x1503aad0..0x1503ab4d 线性解码 ret 恰 1（0x1503ab4b ret 4）；全部 jcc/jmp "
      "目标集 = {0x1503ab00,0x1503ab18,0x1503ab1e,0x1503ab29,0x1503ab2a}（拷贝循环内/截停/空串路径）全汇于 "
      "push 0(c_init)→call 0x1503ba80 无条件单一路径＝无失败出口。NULL 参无门：0x1503aaea `movzx eax,"
      "[edx]` 读在 0x1503aaf3 测前＝空指针无检查（运行期崩溃行为归 TR-HARNESS 照录）。")

    # ---------------- S3 Storm.dll 内部四站 ----------------
    w("S3＝Storm.dll 内部四站（EV11 §④ 站址复钉；消费窗类标为本窗新档）：")
    storm_tags = {}
    for site in sorted(STORM_SITES):
        off = storm_pe.off(site - IBS)
        cb = storm_pe.data[off:off + 5]
        rel = struct.unpack_from("<i", cb, 1)[0]
        tgt = site + 5 + rel
        check("s3:target-%08x" % site, cb[0] == 0xE8 and tgt == F590, "%s->%08x" % (cb.hex(), tgt))
        tag, evs, win, stopped = tag_of(storm_pe, IBS, site)
        storm_tags[site] = tag
        evtxt = ",".join(k for k, _t, _a in evs)
        w("  0x%08x E8→0x1503aad0（导出面） tag=%s ev=[%s] stop=%s" % (site, tag, evtxt, stopped))
    for va, hx, txt in STORM_PUSH:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s3:push-%08x" % va, ok, "%s!=%s" % (got, hx))
    for va, hx in STORM_HOST_PRO:
        ok, got = pin_bytes(storm_pe, IBS, va, hx)
        check("s3:pro-%08x" % va, ok, got)
    check("s3:tags-known", all(t in PRIMARY_ORDER for t in storm_tags.values()), storm_tags)
    w("  勘正（E-0221 增补④ prose 机器翻面·旧文不动）：四站 E8 目标全＝导出 0x1503aad0（byte 钉 s3:target-*），"
      "核 rel32 唯一站 0x1503ab37∈Storm!590 体（s1:core-caller-one）——Storm.dll 内部调用全走导出路径＝"
      "c_init 恒 0，「核 c_init 槽取 caller 侧值＝Storm 内部用法地址/值相关（导出面无涉）」读法不成立"
      "（[核 ebp+8] 槽 = push 0 隐藏第三参，与导出路径同）。")

    # ---------------- S4 Game.dll 301 站谱 ----------------
    tags_g = {}
    zero_gate = 0
    for st in g8:
        tag, evs, win, stopped = tag_of(game_pe, IBG, st)
        tags_g[st] = tag
        for k, t, _a in evs:
            if k == "CMP_HASH":
                mnem, rest = t.split(" ", 1)
                ops = [x.strip() for x in rest.split(",")]
                if mnem == "test" or "0" in ops:
                    zero_gate += 1
    check("s4:zero-gate-zero", zero_gate == 0, zero_gate)
    from collections import Counter
    dist_g = Counter(tags_g.values())
    w("S4＝Game.dll 调用面返回值消费谱（301 站逐站类标；站表随后）：")
    w("  主类标分布（首消费事件序）＝" + "·".join("%s=%d" % (k, dist_g[k]) for k in PRIMARY_ORDER if dist_g[k]))
    w("  零哈希→0 门站：301 站窗口内无 `test <哈希>,<哈希>`／`cmp <哈希>,0` 形（%d 处）＝零站按状态码消费返回值。" % zero_gate)
    # 舞步模板面（0xad7+tag 推广计数，确定性报告）
    pat_ad7 = bytes.fromhex("68d70a0000")
    for mod, pe, ib, sec, sites, tagv in (
            ("Game.dll", game_pe, IBG, game_text, g8, TAGS["Game.dll"]),
            ("War3.exe", war_pe, IBW, war_text, sorted(W3_SITES), TAGS["War3.exe"]),
            ("Storm.dll", storm_pe, IBS, storm_text, sorted(STORM_SITES), TAGS["Storm.dll"])):
        pat_tag = struct.pack("<I", tagv)
        n_ad7 = n_tag = 0
        for st in sites:
            o = pe.off(st - ib) + 5
            blk = pe.data[o:o + 48]
            if pat_ad7 in blk:
                n_ad7 += 1
            if pat_tag in blk:
                n_tag += 1
        w("  %s：站后 48B 窗含 push 0xad7（stpl.h 行 0xad7 释放舞步）=%d 站·含 push 0x%08x（tag）=%d 站。"
          % (mod, n_ad7, tagv, n_tag))
    # 既档 join 钉
    w("  既档 join 钉（首 3 条指令 byte+文本对拍）：")
    for label, site, expect in JOINS:
        win = disasm_at(game_pe, IBG, site + 5, 64)
        ok = len(win) >= len(expect) and all(
            win[i][1] == expect[i][0] and (win[i][2] + " " + win[i][3]) == expect[i][1]
            for i in range(len(expect)))
        tag = tags_g.get(site, "?")
        check("s4:join-%08x" % site, ok, [(win[i][1], win[i][2] + " " + win[i][3]) for i in range(min(3, len(win)))])
        w("    0x%08x %s → tag=%s（既档对拍过）" % (site, label, tag))
    # 逐站表
    w("  Game.dll 301 站逐站表（site tag ev=[ kinds ] stop）：")
    for st in g8:
        tag, evs, win, stopped = tag_of(game_pe, IBG, st)
        evtxt = ",".join(k for k, _t, _a in evs)
        w("    0x%08x %s ev=[%s] stop=%s" % (st, tag, evtxt, stopped))

    # ---------------- S5 War3.exe 24 站谱 ----------------
    tags_w = {}
    for st in sorted(W3_SITES):
        tag, evs, win, stopped = tag_of(war_pe, IBW, st)
        tags_w[st] = tag
    dist_w = Counter(tags_w.values())
    w("S5＝War3.exe 调用面返回值消费谱（stub 0x456d5a→jmp [0x45c430]；24 站逐站表随后）：")
    w("  主类标分布＝" + "·".join("%s=%d" % (k, dist_w[k]) for k in PRIMARY_ORDER if dist_w[k]))
    w("  War3.exe 24 站逐站表：")
    for st in sorted(W3_SITES):
        tag, evs, win, stopped = tag_of(war_pe, IBW, st)
        evtxt = ",".join(k for k, _t, _a in evs)
        w("    0x%08x %s ev=[%s] stop=%s" % (st, tag, evtxt, stopped))

    # ---------------- S6 结论 ----------------
    total = len(g8) + len(W3_SITES) + len(STORM_SITES)
    w("S6＝结论（返回值语义谱）：")
    w("  ① 返回值定谳：Storm!590（Ordinal_590）返回值＝eax＝normalize 后名串（a-z→大写＋'/'→'\\'＋0x3ff 截停＋"
      "首 NUL 截停；EV11 §①既档）的 Jenkins-lookup2 变体 c 车值；载体链＝核尾 mov eax,edi→Storm!590 尾段零 eax "
      "触碰→security check 零 eax 写→ret 4；体级单出口无失败分支（s2 双机械证明）＝纯函数返回哈希值，"
      "无状态/错误编码面。")
    w("  ② 调用面全谱＝三模块 %d 站（Game.dll 301 经 thunk 0x6f120694／War3.exe 24 经 stub 0x456d5a／"
      "Storm.dll 内部 4 直呼导出）＝E8 唯一引用通道（E9/FF15/imm32 全零；FF25/绝对引用仅桩与导入表自身）＝"
      "普查面闭。逐站消费类标＝全部按哈希值消费（桶索引/键存储/纯哈希比较/转发参数/工厂键参/宿主返回六类），"
      "零站按状态码消费（s4 零门机械证明）。" % total)
    w("  ③ 消费类谱系（含既档 join；Game.dll 301 站分布＝BUCKET 96／PUSH_ARG 194／CMP_HASH 2／STORE 1／"
      "FACTORY 1／RET_CARRIER 1／CARRIER_ONLY 4／NO_TOUCH 2；War3.exe 24 站＝BUCKET 9／PUSH_ARG 15）："
      "桶索引类＝and 哈希&[宿主+0x24]（对象掩码域）或全局掩码含 -1 惰性门"
      "（FUN_6f07a930 站1/E-0221 事实⑤）；键存储类＝record {+0/+8}=hash（0x6f775f9d 句柄登记体 e0302 R141、"
      "Storm 0x15024e0c、War3.exe 记录建族——同模板跨三模块）；纯哈希比较类＝FUN_6f07a930 站2/3 走查无串复核"
      "＝哈希级折叠（E-0221 事实⑤机械对拍）；转发参数类＝hash 作 insert/槽分配 callee 首参"
      "（194 站＝Game.dll 最大消费族）；"
      "工厂键参类＝0x6f07c31d `mov ecx,eax→call 0x6f07a990`（e0325 R379③ 对拍）；宿主返回类＝0x6f1f8470 "
      "JASS StringHash 原生包装（e0328 L410 对拍）：0x6f0516f0 串转换→NULL/空串门→xor eax,eax 返 0→"
      "非空调 Storm!590→哈希直接作宿主返回值＝**JASS StringHash 空参返 0 与裸导出空串 bd49d10d 两层语义分野**"
      "（storm.rs::string_hash_storm_590 承裸导出面；JASS 门面归 E-0328 域窗消费注记）。")
    w("  ③a 残类四态（站窗定性·深形归域窗按需）：直存直返微体 0x6f129750（站 0x6f129778：hash→[edi] 存储"
      "即返）；尾跳透传 2 站＝0x6f7f85d0 站 0x6f7f85e1／0x6f7fb970 站 0x6f7fba4a（站窗即 jmp，eax=哈希透传"
      "至跳目标）；CARRIER_ONLY 4 站＝0x6f194270/0x6f194770/0x6f194830/0x6f196c60（SEH 帧·0x6f19 装载域·"
      "窗内仅载存即转调）；Storm 0x1503a15c 同形态（ebx 载存后桶用·探索窗在档）。")
    w("  ④ 跨模块 intern 模板三形：0xad7 释放舞步＋stpl.h tag＝Game.dll 0x6f9518fc／Storm.dll 0x150438f8／"
      "War3.exe 0x45ceb8 同构编译三份（站窗 push 形在档）。")
    w("  ⑤ 勘正：E-0221 增补④「核 c_init 槽取 caller 侧值＝Storm 内部用法」machine 翻面（S3 勘正句）；"
      "EV11 ①②③转录/向量族面零触碰原样。")
    w("  ⑥ 沿留移交＝①Game.dll 301 站宿主逐个业务名（E-ID 引用即闭于各消费者档；本窗只按站标类）＝按需"
      "②War3.exe 24 站宿主业务面（启动壳偏好/config 键空间）＝其域窗按需③0x6f0516f0 串转换体级＝按需"
      "④gs fail 路径 0x1503ed11 完整体＝按需⑤EV11 未决9/10（宿主体全形/运行期对拍）原样。")


if __name__ == "__main__":
    main()
    if FAILS:
        print("SELF-CHECK FAIL (%d):" % len(FAILS))
        for f in FAILS:
            print("  -", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d checks)" % NCHECK[0])
    if WRITE:
        os.makedirs(os.path.dirname(SUMM), exist_ok=True)
        with open(SUMM, "wb") as f:
            f.write(("\n".join(LINES) + "\n").encode("utf-8"))
        print("summary written:", SUMM)
        print("summary sha256:", sha256_file(SUMM))
