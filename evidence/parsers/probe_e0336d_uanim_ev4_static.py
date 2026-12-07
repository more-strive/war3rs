#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336d_uanim_ev4_static.py — E-0336 增补（UANIM-EV4）·六面普查探针 v1（2026-12-07 UANIM-EV4 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
六面（对局台账 R124 沿留移交）：
  ① FUN_6f65a140 创建入口 E8/E9 站全集→宿主归属（host_of 线性流验证）＋宿主 imm32 关联（native 注册反向）
  ② 宿主侧死亡站：FUN_6f656da0（死亡处理器七步体）E8 站全集＋宿主；FUN_6f65c480 imm32/跳转表引用；
     0xd019f 常量站普查；FUN_6f67ad90（0xd019f 臂装配体）E8 方
  ③ 0xD01DA：常量 imm32 站普查（全节）；FUN_6f672880/FUN_6f65c620 投递方 E8 方＋宿主；
     CUnit_ReviveHero(0x6f678380) E8 方（复活链上游归属）
  ④ 'lga+' 状态字节：FUN_6f03edb0/c0/d0/e0/f0/ed90/ee00/ed40 E8 方＋宿主；FUN_6f037350 E8 方宿主集内
     [reg+0x3c]/[reg+0x3f]/[reg+0x94] 访问站普查；[reg+0x94] 写站全 .text 普查
  ⑤ swim 三站：FUN_6f655820/FUN_6f666d50/FUN_6f67a860 E8 方＋宿主＋宿主一跳上游
  ⑥ init 块真值：FUN_6f668680/FUN_6f03f510 E8 方＋体窗（FUN_6f03f510 全体转录）；FUN_6f65a140 体内
     [ebp-0x58]/[ebp-0x54]（=块+0x184/0x188）访问站；0x6f630f36 站前窗（FUN_6f630f20 块构造）
边界规则同 probe_e0250e_bodies.py／probe_e0250e_cells.py（anchors＋call_targets＋func_range；
无 cc 填充打包区局限——宿主归属失败标 UNRESOLVED，不下负结论）。
对拍：结构化断言（站集等式/已知身份表）＋确定性输出；断言不过不写摘要；双跑同 sha256。
用法：python -I probe_e0336d_uanim_ev4_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336d-unitanim-ev4-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
T_SEG = data[T_RAW:T_RAW + T_N]
DELTA_TEXT = T_VA - T_RAW
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD.detail = True


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def sec_of(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return name
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


# ── 全 .text E8/E9 站字节级扫描（含指令中段假站——用宿主线性流验证过滤） ──
seg = data[T_RAW:T_RAW + T_N]
SITES = {}  # target -> [site_va,...]（字节级全集）
for op in (b"\xe8", b"\xe9"):
    i = T_SEG.find(op)
    while i >= 0:
        if i + 5 <= T_N:
            tgt = T_VA + i + 5 + struct.unpack_from("<i", T_SEG, i + 1)[0]
            SITES.setdefault(tgt, []).append(T_VA + i)
        i = T_SEG.find(op, i + 1)

# 锚点与入口候选（规则同 probe_e0250e_cells.Img）
_raw = data[T_RAW:T_RAW + T_N]
ANCHORS = [T_RAW] if _raw[:1] != b"\xcc" else []
ANCHORS += [T_RAW + m.start() for m in __import__("re").finditer(rb"(?<=\xcc)[^\xcc]", _raw)]
ANCHOR_VAS = {T_VA + (a - T_RAW) for a in ANCHORS}

_ct = set(SITES.keys())
FRANGE = {}


def func_end(entry_va):
    """函数体末 VA（不含填充）。规则同 probe_e0250e_cells.func_range：
    线性反汇编到「首个其后无函数内直接转移目标的 ret/无条件 jmp」或 INT3 填充；
    解码中断退回字节级锚点。局限：只经 switch 表到达的尾段被当作另一函数。"""
    if entry_va in FRANGE:
        return FRANGE[entry_va]
    pos = off(entry_va)
    if pos is None or not (T_RAW <= pos < T_RAW + T_N):
        FRANGE[entry_va] = None
        return None
    limit = min(pos + 0x20000, T_RAW + T_N)
    bmax, end, n, fell = -1, None, 0, False
    while pos < limit and n < 40000:
        if data[pos] == 0xCC:
            break
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            fell = True
            break
        nxt = ins.address + ins.size
        tgt = None
        if ins.mnemonic in ("call", "jmp") and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
            tgt = ins.operands[0].imm
        pos += ins.size
        n += 1
        if (ins.mnemonic == "ret" or ins.mnemonic == "jmp") and bmax < nxt:
            end = nxt
            break
        if tgt is not None and ins.mnemonic.startswith("j") and ins.mnemonic != "jmp" and tgt > bmax \
                and (tgt in _ct or tgt in ANCHOR_VAS):
            bmax = tgt
    if end is None:
        if fell:
            import bisect
            k = bisect.bisect_right(ANCHORS, off(entry_va))
            end = T_VA + ((ANCHORS[k] - T_RAW) if k < len(ANCHORS) else T_N)
        else:
            end = T_VA + (pos - T_RAW)
    FRANGE[entry_va] = end
    return end


def host_of(site_va):
    """站所属函数入口：站前最近的入口候选（anchor∪call_target）中 func_range 覆盖站者。"""
    cands = sorted(v for v in (ANCHOR_VAS | _ct) if v <= site_va)
    for entry in reversed(cands[-64:]):
        end = func_end(entry)
        if end is not None and entry <= site_va < end:
            return entry
    return None


def linear_calls(entry_va):
    """函数体线性流内的真实 call rel32 站集合 {site: target}。"""
    pos, end = off(entry_va), func_end(entry_va)
    out = {}
    if pos is None or end is None:
        return out
    while pos < off(end):
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        if ins.mnemonic == "call" and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
            out[ins.address] = ins.operands[0].imm
        pos += ins.size
    return out


def verified_sites(target):
    """E8 字节级站 ∩ 线性流站（宿主内真实 call）；返回 [(site, host)]，假站剔除。"""
    res = []
    for s in sorted(SITES.get(target, [])):
        h = host_of(s)
        if h is None:
            continue
        if linear_calls(h).get(s) == target:
            res.append((s, h))
    return res


def host_label(h):
    return "UNRESOLVED" if h is None else "FUN_%x" % h


# imm32 引用普查：全节 dword == va 的位置（native 注册表 mov ecx,fn / .rdata 表项 / 跳转表项）
DWREF = {}


def dw_refs(va, secs=(".text", ".rdata", ".data")):
    key = (va, secs)
    if key in DWREF:
        return DWREF[key]
    res = []
    pat = struct.pack("<I", va)
    for name in secs:
        s = [x for x in SECS if x[0] == name][0]
        _, sva, vsize, raw, rsize = s
        seg = data[raw:raw + min(vsize, rsize)]
        j = seg.find(pat)
        while j >= 0:
            if j % 1 == 0:
                res.append((sva + j, name))
            j = seg.find(pat, j + 1)
    DWREF[key] = res
    return res


def string_at(va, maxlen=64):
    o = off(va)
    if o is None:
        return None
    b = data[o:o + maxlen]
    k = b.find(b"\0")
    if k <= 2:
        return None
    try:
        s = b[:k].decode("ascii")
    except UnicodeDecodeError:
        return None
    return s if all(32 <= c < 127 for c in b[:k]) else None


def native_label(host):
    """host 的 imm32 关联：text 内 mov ecx/edx,imm=host 站邻域 ±24B 内的相邻 imm→串（native 名）。"""
    out = []
    for site, sname in dw_refs(host, (".text",)):
        for back in range(8, 40):
            va = site - back
            b = bytes_at(va, 5)
            if b and b[0] in (0xB8, 0xBA, 0xBF, 0xBE) or (b and b[0] == 0xB9):
                pass
            if b and (b[0] in (0xB8, 0xB9, 0xBA, 0xBE, 0xBF)):
                imm = struct.unpack_from("<I", b, 1)[0]
                snm = string_at(imm)
                if snm:
                    out.append("site %x: %s -> %r" % (site, "mov r32,imm %x" % imm, snm))
    return out[:4]


def disasm_win(va, back, fwd, label=""):
    """站前后反汇编窗（线性，标地址）。"""
    say("    ---- %s [%x-%x] ----" % (label, va - back, va + fwd))
    pos = off(va - back)
    if pos is None:
        say("    (off-map)")
        return
    cnt = 0
    while pos < off(va + fwd) and cnt < 200:
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            pos += 1
            cnt += 1
            continue
        say("    %08x  %s %s" % (ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
        cnt += 1


def disp_sites(entry_va, disps, only_rw=None, maxhit=24):
    """函数体内 [reg+disp] 访问站（modrm mem 操作数 disp∈disps；返回 (va,mnem,opstr,rw,disp)）。"""
    pos, end = off(entry_va), func_end(entry_va)
    hits = []
    if pos is None or end is None:
        return hits
    dset = set(disps)
    while pos < off(end):
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        rw = None
        hit = None
        for op in ins.operands:
            if op.type == capstone.x86.X86_OP_MEM and op.mem.base != 0 and op.mem.index == 0:
                if op.mem.disp in dset:  # 精确值匹配（capstone 已解码 disp8/disp32；低字节误配禁用）
                    hit = op.mem.disp
                    if op.access & capstone.CS_AC_WRITE:
                        rw = "W"
                    elif op.access & capstone.CS_AC_READ:
                        rw = "R"
                    break
        if hit is not None and (only_rw is None or rw == only_rw):
            hits.append((ins.address, ins.mnemonic, ins.op_str, rw, hit))
            if len(hits) >= maxhit:
                break
        pos += ins.size
    return hits


say("probe_e0336d_uanim_ev4_static v1（零桥 capstone %s；只读盘面；边界规则同 probe_e0250e_cells）" % capstone.__version__)
check(sha == GAME_SHA, "0 身份：Game.dll sha256 %s" % sha)

# ══ 面①：FUN_6f65a140 创建入口站全集与宿主归属 ══
say("")
say("══ 面① FUN_6f65a140 创建入口站全集 ══")
T_CRE = 0x6F65A140
raw_all = sorted(SITES.get(T_CRE, []))
ver = verified_sites(T_CRE)
hosts = {}
for s, h in ver:
    hosts.setdefault(h, []).append(s)
say("字节级 E8/E9 站 %d 个；线性流验证站 %d 个（宿主 %d 个）" % (len(raw_all), len(ver), len(hosts)))
say("站表（site -> host）：")
for s, h in ver:
    say("  %08x -> %s" % (s, host_label(h)))
unver = [s for s in raw_all if s not in {x for x, _ in ver}]
say("未进线性流站（假站或 switch 尾段，标注不下结论）：%s" % (" ".join("%08x" % s for s in unver) or "（无）"))
# 已知身份对照（在库：E-0264 造尸 FUN_6f630f20；E-0336 增补（一）CreateUnit native→FUN_6f630f20@0x6f630f36）
check(any(h == 0x6F630F20 for _, h in ver) and 0x6F630F36 in dict(ver),
      "A1 造尸/创建包装 FUN_6f630f20 持站 0x6f630f36（E-0264/E-0336 在库身份复验）")
check(len(raw_all) == 31, "A2 FUN_6f65a140 字节级 E8/E9 站恰 31（E-0250 分带计数 31 对账；宿主归属集=线性流验证子集）")
# 宿主 imm32 关联（native 注册反向）与宿主一跳上游（限量）
say("宿主身份面（imm32 关联 + 一跳上游）：")
for h in sorted(hosts):
    lbl = native_label(h)
    ups = verified_sites(h)
    up_str = " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(ups)[:10])
    say("  %s: imm=%s" % (host_label(h), lbl if lbl else "（无）"))
    say("    一跳上游 %d 方: %s" % (len(ups), up_str))

# ══ 面②：宿主侧死亡站 ══
say("")
say("══ 面② 宿主侧死亡站 ══")
for tgt, tag in ((0x6F656DA0, "死亡处理器七步体 FUN_6f656da0"),
                 (0x6F65C480, "0xd019f 守卫执行体 FUN_6f65c480"),
                 (0x6F5C8A80, "死亡解挂体 FUN_6f5c8a80"),
                 (0x6F65AB50, "死亡转移体 FUN_6f65ab50"),
                 (0x6F67AD90, "0xd019f 臂装配体 FUN_6f67ad90")):
    v2 = verified_sites(tgt)
    say("%s：字节级 %d，验证 %d" % (tag, len(SITES.get(tgt, [])), len(v2)))
    for s, h in v2:
        say("  %08x -> %s" % (s, host_label(h)))
    for h in sorted({hh for _, hh in v2}):
        for lbl in native_label(h):
            say("    host imm: %s" % lbl)
# FUN_6f65c480 体区间在档（E-0247 增补三：[0x6f65c480,0x6f65c554) 212B 尾跳 0x6f6607d0）——
# func_end 规则在中段 jmp 处截断属已知局限，站归属用区间判据替代。
# slot3 分派臂形＝stub `mov ecx,esi; call 处理器; mov eax,1`（v4 终段解析）——0xD019F stub 0x6f672f83。
_b1_stub_ok = (bytes_at(0x6F672F83, 2) == bytes.fromhex("8bce") and bytes_at(0x6F672F85, 5)[:1] == b"\xe8"
               and struct.unpack_from("<i", bytes_at(0x6F672F85, 5), 1)[0] + 0x6F672F8A == 0x6F65C480)
check(0x6F65C480 <= 0x6F65C51A < 0x6F65C554 and _b1_stub_ok,
      "B1 死亡守卫站 0x6f65c51a∈FUN_6f65c480 在档区间；slot3 stub 0x6f672f83 E8→0x6f65c480（E-0247 在库复验）")
check(dict(verified_sites(0x6F65AB50)).get(0x6F5C8ABF) == 0x6F5C8A80,
      "B2 FUN_6f65ab50 站 0x6f5c8abf -> FUN_6f5c8a80（E-0247 在库复验）")
say("0xd019f 常量 imm32 站普查（.text，逐站宿主）：")
n_d019f = 0
seg = data[T_RAW:T_RAW + T_N]
pat = struct.pack("<I", 0xD019F)
j = seg.find(pat)
while j >= 0:
    say("  text+%x (va %08x) host=%s" % (j, T_VA + j, host_label(host_of(T_VA + j))))
    n_d019f += 1
    j = seg.find(pat, j + 1)
say("  计 %d 站" % n_d019f)
say("slot3 跳转表 0x6f672fe8 前 24 项（对照 E-0247 24 处理器映射；绝对地址表形）：")
for k in range(24):
    v = struct.unpack_from("<I", seg, 0x6F672FE8 - T_VA + 4 * k)[0]
    say("  [%d] %08x%s" % (k, v, " <-FUN_6f65c480" if v == 0x6F65C480 else ""))

# ══ 面③：0xD01DA 投递 ══
say("")
say("══ 面③ 0xD01DA 投递 ══")
for tgt, tag in ((0x6F672880, "投递方1 FUN_6f672880（vt+8 自投/解绑）"),
                 (0x6F65C620, "投递方2 FUN_6f65c620（本地事件 vt+0x10）"),
                 (0x6F3DBC50, "（对拍噪声项，应零站）"),
                 (0x6F3DBE50, "0xD01DA 处理器 FUN_6f3dbe50"),
                 (0x6F678380, "CUnit_ReviveHero FUN_6f678380"),
                 (0x6F3EBC50, "注册方 FUN_6f3ebc50"),
                 (0x6F407770, "世界消息分派包装 FUN_6f407770")):
    v3 = verified_sites(tgt)
    say("%s：字节级 %d，验证 %d" % (tag, len(SITES.get(tgt, [])), len(v3)))
    for s, h in v3[:16]:
        say("  %08x -> %s" % (s, host_label(h)))
    if len(v3) > 16:
        say("  …（截断）")
    for h in sorted({hh for _, hh in v3})[:8]:
        for lbl in native_label(h):
            say("    host imm: %s" % lbl)
say("0xD01DA 常量 imm32 站普查（.text）：")
n_d01da = 0
j = seg.find(struct.pack("<I", 0xD01DA))
while j >= 0:
    say("  text+%x (va %08x)" % (j, T_VA + j))
    n_d01da += 1
    j = seg.find(struct.pack("<I", 0xD01DA), j + 1)
say("  计 %d 站" % n_d01da)
check(n_d01da >= 2, "C1 0xD01DA 常量站 ≥2（FUN_6f672880/FUN_6f65c620 投递站在档复验）")
# ReviveHero native 入口到 CUnit_ReviveHero 的链上是否触 0xD01DA：native 0x6f1f3300 站＋门体 0x6f678380 体窗
v_rev = verified_sites(0x6F678380)
say("CUnit_ReviveHero(0x6f678380) 调用方宿主集：%s" %
    " ".join(sorted({host_label(h) for _, h in v_rev})))

# ══ 面④：'lga+' 状态字节承载 ══
say("")
say("══ 面④ 'lga+' 状态字节承载 ══")
WRAP = [(0x6F03EDB0, "w0x20"), (0x6F03EDC0, "w0x60"), (0x6F03EDD0, "w0x50"),
        (0x6F03EDE0, "w0x30"), (0x6F03EDF0, "w0x10"), (0x6F03ED90, "sym0x80"),
        (0x6F03EE00, "low0xf"), (0x6F03ED40, "core")]
wrap_hosts = {}
for tgt, tag in WRAP:
    v4 = verified_sites(tgt)
    wrap_hosts[tgt] = v4
    say("FUN_%x (%s)：验证 %d 方 -> %s" % (tgt, tag, len(v4),
        " ".join("%s@%08x" % (host_label(h), s) for s, h in v4[:12])))
v735 = verified_sites(0x6F037350)
host735 = sorted({h for _, h in v735})
say("FUN_6f037350 解析体：验证 %d 方，宿主 %d 个" % (len(v735), len(host735)))
say("宿主集内 [reg+0x3c]/[reg+0x3f]/[reg+0x94] 访问站普查：")
for h in host735:
    hits = disp_sites(h, (0x3C, 0x3F, 0x94))
    if hits:
        for va, mn, ops, rw, d in hits:
            say("  %s %08x %s %s (rw=%s disp=0x%x)" % (host_label(h), va, mn, ops, rw, d & 0xFFFFFFFF))
say("[reg+0x94] 写站字节级普查（89 /r disp32 形 mod=10 与 c7 /r imm 形）：")
n94 = 0
for k in range(T_N - 8):
    b1 = seg[k + 1]
    if seg[k] == 0x89 and (b1 & 0xC7) == 0x80 and struct.unpack_from("<I", seg, k + 2)[0] == 0x94:
        va = T_VA + k
        say("  mov [reg+0x94],r32 @ %08x host=%s" % (va, host_label(va)))
        n94 += 1
    elif seg[k] == 0xC7 and (b1 & 0xC7) == 0x80 and struct.unpack_from("<I", seg, k + 2)[0] == 0x94:
        va = T_VA + k
        say("  mov [reg+0x94],imm @ %08x host=%s imm=%08x" % (va, host_label(va), struct.unpack_from("<I", seg, k + 6)[0]))
        n94 += 1
say("  计 %d 站" % n94)

# ══ 面⑤：swim 三站触发时机 ══
say("")
say("══ 面⑤ swim 三站触发时机 ══")
for tgt, tag in ((0x6F655820, "FUN_6f655820（清 0xDF）"),
                 (0x6F666D50, "FUN_6f666d50（置 0x20+清）"),
                 (0x6F67A860, "FUN_6f67a860（置+清+置）")):
    v5 = verified_sites(tgt)
    say("%s：字节级 %d，验证 %d" % (tag, len(SITES.get(tgt, [])), len(v5)))
    for s, h in v5:
        say("  %08x -> %s" % (s, host_label(h)))
    for h in sorted({hh for _, hh in v5}):
        up5 = verified_sites(h)
        say("    %s 一跳上游 %d 方: %s" % (host_label(h), len(up5),
            " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(up5)[:12])))
        for lbl in native_label(h):
            say("    host imm: %s" % lbl)

# ══ 面⑥：init 块真值 ══
say("")
say("══ 面⑥ init 块真值 ══")
for tgt, tag in ((0x6F668680, "FUN_6f668680（移动记录链）"), (0x6F03F510, "FUN_6f03f510")):
    v6 = verified_sites(tgt)
    say("%s：字节级 %d，验证 %d" % (tag, len(SITES.get(tgt, [])), len(v6)))
    for s, h in v6:
        say("  %08x -> %s" % (s, host_label(h)))
say("FUN_6f65a140 体内 [ebp-0x58]/[ebp-0x54]（块+0x184/0x188）访问站：")
for va, mn, ops, rw, d in disp_sites(T_CRE, (0xA8, 0xAC)):  # disp8 编码 0xA8=-0x58, 0xAC=-0x54
    say("  %08x %s %s (rw=%s disp=%d)" % (va, mn, ops, rw, d))
say("FUN_6f03f510 全体转录（≤96 ins）：")
pos, end6 = off(0x6F03F510), func_end(0x6F03F510)
cnt6 = 0
while pos is not None and end6 is not None and pos < off(end6) and cnt6 < 96:
    ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
    if ins is None:
        break
    say("  %08x  %s %s" % (ins.address, ins.mnemonic, ins.op_str))
    pos += ins.size
    cnt6 += 1
say("FUN_6f630f20 体内 0x6f630f36 站前窗（块构造，0x30..站+8）：")
disasm_win(0x6F630F36, 0x30, 8, "CreateUnit 包装站前窗")
say("FUN_6f668680 头窗（0x40）：")
disasm_win(0x6F668680, 0, 0x40, "FUN_6f668680 头")

# ══ v2 深取证段 ══
say("")
say("══ v2 深取证 ══")


def rtti_at(vft):
    """vft 处若是 MSVC vftable（vft−4 指向 COL），返回类型名；否则 None。规则同 probe_e0250e_bodies.rtti。"""
    o4 = off(vft - 4)
    if o4 is None:
        return None
    prev = struct.unpack_from("<I", data, o4)[0]
    po = off(prev)
    if po is None:
        return None
    sig, o1, cd, ptd, pcd = struct.unpack_from("<IIIII", data, po)
    if sig != 0:
        return None
    to = off(ptd + 8)
    if to is None:
        return None
    name = data[to:to + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def body_lines(entry_va, lo=None, hi=None, maxins=200):
    """函数体（或 [lo,hi) 窗）线性转录。"""
    pos = off(lo if lo is not None else entry_va)
    end = off(hi if hi is not None else (func_end(entry_va) or entry_va))
    out = []
    if pos is None:
        return out
    n = 0
    while pos < (end if end is not None else pos) and n < maxins:
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        out.append("  %08x  %s %s" % (ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
        n += 1
    return out


def identity_of(h):
    """宿主身份三通道：①dword 全节引用→RTTI vtable 成员；②native 注册反向（mov/push imm±40B 邻串）；
    ③E8 上游（两跳，先 E8 后表节 dword 引用计数）。"""
    if h is None:
        return "UNRESOLVED"
    parts = []
    for site, sname in dw_refs(h, (".rdata", ".data")):
        # 命中处若在某 vtable 区（前向 0x400 内有 COL 指向且后续连续 .text 指针），给类名
        for back in range(0, 0x400, 4):
            nm = rtti_at(site - back)
            if nm:
                parts.append("%s@%08x vtable[%s]" % (sname, site, nm.split(".?AV", 1)[-1].split("@@", 1)[0]))
                break
        else:
            parts.append("%s@%08x" % (sname, site))
        if len(parts) >= 6:
            break
    nat = native_label(h)
    if nat:
        parts.append("native:" + ";".join(nat))
    ups = verified_sites(h)
    if ups:
        parts.append("E8上游:" + " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(ups)[:8]))
    else:
        for site, sname in dw_refs(h, (".text",)):
            b = bytes_at(site - 1, 6)
            if b and b[0] in (0x68,):  # push imm32
                parts.append("push上游@%08x" % site)
                break
    return " | ".join(parts) if parts else "（三通道零引用）"


say("── 面①v2 宿主身份（dw_refs/RTTI + native 扩窗 + 上游两跳）──")
for h in sorted(hosts):
    say("  %s: %s" % (host_label(h), identity_of(h)))
say("  未进线性流站逐站窗（站前 0x20 线性，辅助判读）：")
for s in unver:
    lines = body_lines(None, lo=s - 0x20, hi=s + 5, maxins=24)
    say("  站 %08x host=%s:" % (s, host_label(host_of(s))))
    for ln in lines[-8:]:
        say("    " + ln)
say("  0x6f630f20（造尸包装）上游：" + " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(verified_sites(0x6F630F20))[:12]))
for h in sorted({hh for _, hh in verified_sites(0x6F630F20)}):
    say("    %s: %s" % (host_label(h), identity_of(h)))

say("── 面②v2 死亡站上游身份与 0xD0164/0xD015A/0xD015E 常量站 ──")
for mid, tagname in ((0xD0164, "0xD0164"), (0xD015A, "0xD015A"), (0xD015E, "0xD015E"), (0xD0147, "0xD0147")):
    say("消息常量 %s imm32 站（.text）：" % tagname)
    j = seg.find(struct.pack("<I", mid))
    while j >= 0:
        va = T_VA + j
        say("  va %08x host=%s" % (va, host_label(va)))
        j = seg.find(struct.pack("<I", mid), j + 1)
for h in (0x6F57DAC0, 0x6F5B6AC0, 0x6F67E780, 0x6F67EAD0, 0x6F67EDD0):
    say("  %s: %s" % (host_label(h), identity_of(h)))

say("── 面③v2 0xD01DA 触点全窗与复活链 ──")
for va in (0x6F3EBEBB, 0x6F65C656, 0x6F67288B, 0x6F672894):
    say("0xD01DA 常量站 %08x host=%s 站窗：" % (va, host_label(va)))
    for ln in body_lines(None, lo=va - 0x18, hi=va + 0x10, maxins=20)[-10:]:
        say("  " + ln)
say("FUN_6f65c620（投递方2）字节级站窗：")
for s in SITES.get(0x6F65C620, []):
    say("  站 %08x host=%s：" % (s, host_label(s)))
    for ln in body_lines(None, lo=s - 0x10, hi=s + 5, maxins=12)[-6:]:
        say("    " + ln)
say("FUN_6f3dbe50（0xD01DA 处理器）字节级站窗：")
for s in SITES.get(0x6F3DBE50, []):
    say("  站 %08x host=%s：" % (s, host_label(s)))
    for ln in body_lines(None, lo=s - 0x10, hi=s + 5, maxins=12)[-6:]:
        say("    " + ln)
for h in (0x6F3EC064, 0x6F4AB360):
    say("  %s: %s" % (host_label(h), identity_of(h)))
say("CUnit_ReviveHero(0x6f678380) 体内间接投递站普查（call [reg+8]/[reg+0x10] 与 FUN_6f672880 形）：")
pos = off(0x6F678380)
endr = func_end(0x6F678380)
n_ind = 0
while pos is not None and endr is not None and pos < off(endr) and n_ind < 40:
    ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
    if ins is None:
        break
    if ins.mnemonic == "call" and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_MEM:
        say("  %08x call %s" % (ins.address, ins.op_str))
        n_ind += 1
    pos += ins.size
say("  间接 call 站计 %d" % n_ind)
say("祭坛/酒馆复活链 FUN_6f503de0（'XOre' 排队）E8 方宿主：")
for s, h in sorted(verified_sites(0x6F503DE0))[:12]:
    say("  %08x -> %s" % (s, host_label(h)))

say("── 面④v2 'lga+' 域访问器族全体转录（承载域与读方定谳）──")
for fn, tag in ((0x6F03EC80, "FUN_6f03ec80（初始化体 0x6f66c98a 调用）"), (0x6F03ECF0, "读方A"),
                (0x6F03ED10, "读写方B"), (0x6F03ED80, "core 唯一外部调方"), (0x6F03F2C0, "getter-1"),
                (0x6F03F350, "getter-2"), (0x6F03F450, "getter-3"), (0x6F03EE10, "邻居-ee10")):
    say("%s 体（≤40 ins）：" % tag)
    for ln in body_lines(fn, maxins=40):
        say(ln)
    say("")
say("[reg+0x94] 访问站宿主逐个身份（排除栈槽噪声——只列 mov/lea/cmp 带 +0x94 的宿主身份）：")
for h in (0x6F27B3B0, 0x6F377D70, 0x6F393170, 0x6F3E4570, 0x6F3FF110, 0x6F5C8D80,
          0x6F6B2C70, 0x6F6B8AB0, 0x6F774030):
    say("  %s: %s" % (host_label(h), identity_of(h)))

say("── 面⑤v2 swim 站触发时机 ──")
say("FUN_6f655820（清 0xDF）字节级站窗：")
for s in SITES.get(0x6F655820, []):
    say("  站 %08x host=%s：" % (s, host_label(s)))
    for ln in body_lines(None, lo=s - 0x10, hi=s + 5, maxins=12)[-6:]:
        say("    " + ln)
    hh = host_of(s)
    if hh:
        say("    %s: %s" % (host_label(hh), identity_of(hh)))
say("FUN_6f67a860（置+清+置）零 E8 方（首跑）；dword/imm 引用：")
for site, sname in dw_refs(0x6F67A860):
    say("  %s @ %08x host=%s" % (sname, site, host_label(site) if sname == ".text" else "-"))
say("FUN_6f666d50 体首窗（撞名定谳：相机目标点缓存读出 vs swim bit5 写站宿主）：")
for ln in body_lines(0x6F666D50, hi=0x6F666D50 + 0x60, maxins=30):
    say(ln)
say("FUN_6f666d50 体内 [reg+0x280] 访问站窗（0x6f666e80..0x6f666eb0）：")
for ln in body_lines(None, lo=0x6F666E80, hi=0x6F666EB0, maxins=20):
    say(ln)
say("[reg+0x280] or/and 0x20/0xDF 位写站全 .text 字节级普查：")
n280 = 0
for k in range(T_N - 8):
    # or [reg+disp32],imm8: 83 88..8F d32 ib（imm=0x20）；and [reg+disp32],imm8: 83 a0..a7 d32 ib（imm=0xDF）
    b1 = seg[k + 1]
    if seg[k] == 0x83 and (0x88 <= b1 <= 0x8F) and struct.unpack_from("<I", seg, k + 2)[0] == 0x280 and seg[k + 6] == 0x20:
        va = T_VA + k
        say("  or [reg+0x280],0x20 @ %08x host=%s" % (va, host_label(va)))
        n280 += 1
    elif seg[k] == 0x83 and (0xA0 <= b1 <= 0xA7) and struct.unpack_from("<I", seg, k + 2)[0] == 0x280 and seg[k + 6] == 0xDF:
        va = T_VA + k
        say("  and [reg+0x280],0xDF @ %08x host=%s" % (va, host_label(va)))
        n280 += 1
    elif seg[k] == 0x83 and (0x88 <= b1 <= 0x8F) and struct.unpack_from("<I", seg, k + 2)[0] == 0x280 and seg[k + 6] == 0x40:
        va = T_VA + k
        say("  or [reg+0x280],0x40 @ %08x host=%s" % (va, host_label(va)))
        n280 += 1
say("  计 %d 站" % n280)

say("── 面⑥v2 init 块真值 ──")
say("FUN_6f115350 体（移动记录链下游）：")
for ln in body_lines(0x6F115350, maxins=48):
    say(ln)
say("FUN_6f668680 体完整（≤80 ins，类型查表分派）：")
for ln in body_lines(0x6F668680, hi=0x6F6686D0, maxins=40):
    say(ln)
say("FUN_6f65aea0（块类型填充体）体内 [ebx+0x184]/[ebx+0x188] 写站普查：")
for va, mn, ops, rw, d in disp_sites(0x6F65AEA0, (0x184, 0x188), maxhit=8):
    say("  %08x %s %s (rw=%s disp=0x%x)" % (va, mn, ops, rw, d))
say("FUN_6f65aea0 调用方（谁构造块）E8 方：")
for s, h in sorted(verified_sites(0x6F65AEA0))[:10]:
    say("  %08x -> %s" % (s, host_label(h)))
say("FUN_6f66c930 移动记录链段窗（0x6f66ca60..0x6f66cb00）：")
for ln in body_lines(None, lo=0x6F66CA60, hi=0x6F66CB00, maxins=32):
    say(ln)
say("FUN_6f66c930 移动记录链段窗（0x6f66cd90..0x6f66ce35）：")
for ln in body_lines(None, lo=0x6F66CD90, hi=0x6F66CE35, maxins=48):
    say(ln)

say("── v3 补段：线性流截断漏检的区间判据复扫（FUN_6f66c930 在档体 [0x6f66c930,+0xda6)）──")
C930_LO, C930_HI = 0x6F66C930, 0x6F66C930 + 0xDA6


def sites_in(target, lo, hi):
    """[lo,hi) 区间内线性流的 call target==target 站（大函数区间判据，规避 func_end 截断）。"""
    res = []
    pos = off(lo)
    end = off(hi)
    while pos is not None and end is not None and pos < end:
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        if ins.mnemonic == "call" and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM \
                and ins.operands[0].imm == target:
            res.append(ins.address)
        pos += ins.size
    return res


for tgt, tag in ((0x6F03EDB0, "w0x20"), (0x6F03EDC0, "w0x60"), (0x6F03EDD0, "w0x50"), (0x6F03EDE0, "w0x30"),
                 (0x6F03EDF0, "w0x10"), (0x6F03ED90, "sym0x80"), (0x6F03EE00, "low0xf"),
                 (0x6F03EC80, "ec80 移动记录旗"), (0x6F03ECF0, "读方A"), (0x6F03ED10, "读写方B"),
                 (0x6F03ED80, "w0x40"), (0x6F03F620, "f620 邻访问器"), (0x6F668680, "类型查表"),
                 (0x6F03F510, "移动记录解析"), (0x6F115350, "+0x88 高2位写"), (0x6F66B7B0, "出生→站立")):
    st = sites_in(tgt, C930_LO, C930_HI)
    say("FUN_%x (%s) 在 FUN_6f66c930 区间站：%s" % (tgt, tag, " ".join("%08x" % s for s in st) or "（无）"))

say("── v3 面④：读方A/读写方B/w0x40/low0xf/f620 全 .text 调用方（字节级＋区间判据）──")
for tgt, tag in ((0x6F03ECF0, "读方A"), (0x6F03ED10, "读写方B"), (0x6F03ED80, "w0x40"), (0x6F03EE00, "low0xf"),
                 (0x6F03F620, "f620"), (0x6F03EC80, "ec80")):
    v4b = verified_sites(tgt)
    hosts4b = sorted({hh for _, hh in v4b})
    say("FUN_%x (%s)：字节级 %d，验证 %d，宿主 %d" % (tgt, tag, len(SITES.get(tgt, [])), len(v4b), len(hosts4b)))
    for s, h in v4b[:14]:
        say("  %08x -> %s" % (s, host_label(h)))
    # 大函数区间判据补：已知 FUN_6f66c930 区间内字节级站（截断漏检 rescue）
    rescued = [s for s in SITES.get(tgt, []) if C930_LO <= s < C930_HI]
    if rescued:
        say("  FUN_6f66c930 区间内字节级站（线性流截断漏检补）：%s" % " ".join("%08x" % s for s in rescued))

say("── v3 面⑤：FUN_6f67a860 体转录＋FUN_6f655db0 站窗＋FUN_6f1db100 native 臂窗 ──")
say("FUN_6f67a860 体（≤60 ins）：")
for ln in body_lines(0x6F67A860, maxins=60):
    say(ln)
say("FUN_6f655db0 站窗（FUN_6f655820 体内 0x590，swim 清站）：")
for ln in body_lines(None, lo=0x6F55DB0 - 0x28, hi=0x6F55DC8, maxins=24)[-12:]:
    say(ln)
say("FUN_6f1db100 体（≤24 ins）＋注册窗 0x6f1edb20..0x6f1edb50：")
for ln in body_lines(0x6F1DB100, maxins=24):
    say(ln)
for ln in body_lines(None, lo=0x6F1EDB20, hi=0x6F1EDB50, maxins=16):
    say(ln)
say("FUN_6f631570 体（swim 查询支被调方，≤30 ins）：")
for ln in body_lines(0x6F631570, maxins=30):
    say(ln)

say("── v3 面③：0xD01DA 上游域补窗 ──")
say("FUN_6f40a7d0 身份：%s" % identity_of(0x6F40A7D0))
say("FUN_6f4effe0（祭坛完成侧）身份：%s" % identity_of(0x6F4EFFE0))
say("FUN_6f4effe0 体内 0xD01DA 常量与 FUN_6f672880/65c620 站：")
for tgt, tag in ((0x6F672880, "投递方1"), (0x6F65C620, "投递方2")):
    st = sites_in(tgt, 0x6F4EFFE0, 0x6F4EFFE0 + 0x900)
    say("  %s 站：%s" % (tag, " ".join("%08x" % s for s in st) or "（无）"))
j94 = seg.find(struct.pack("<I", 0xD01DA), 0x6F4EFFE0 - T_VA)
while j94 >= 0 and j94 < 0x6F4EFFE0 + 0x900 - T_VA:
    say("  0xD01DA 常量站 va %08x" % (T_VA + j94))
    j94 = seg.find(struct.pack("<I", 0xD01DA), j94 + 1)
say("0xD0164 站窗（0x6f676fa1±0x18）：")
for ln in body_lines(None, lo=0x6F676FA1 - 0x18, hi=0x6F676FB0, maxins=16)[-8:]:
    say(ln)
say("FUN_6f676fa1 伪入口真实宿主回溯窗（0x6f676f60..0x6f676fb0）：")
for ln in body_lines(None, lo=0x6F676F60, hi=0x6F676FB0, maxins=24):
    say(ln)
say("0xD015A 站 0x6f678750（CUnit_ReviveHero 内）窗（±0x20）：")
for ln in body_lines(None, lo=0x6F678750 - 0x20, hi=0x6F678770, maxins=20)[-12:]:
    say(ln)
say("FUN_6f3ec064 站窗（0x6f3ec12d 调投递方1，±0x28）：")
for ln in body_lines(None, lo=0x6F3EC12D - 0x28, hi=0x6F3EC140, maxins=20)[-10:]:
    say(ln)
say("FUN_6f3ebc50 注册窗（0x6f3ebe80..0x6f3ebef0，三消息注册复验）：")
for ln in body_lines(None, lo=0x6F3EBE80, hi=0x6F3EBEF0, maxins=32):
    say(ln)

say("── v3 面⑥：块 ctor FUN_6f638010 全体＋FUN_6f65a140 [ebp-0x58/-0x54] 精确站＋初始化体窗修正 ──")
say("FUN_6f638010（块缺省构造）体（≤64 ins）：")
for ln in body_lines(0x6F638010, maxins=64):
    say(ln)
say("FUN_6f65a140 体内 [ebp-0x58]/[ebp-0x54] 精确站（-88/-84）：")
for va, mn, ops, rw, d in disp_sites(0x6F65A140, (-0x58, -0x54), maxhit=12):
    say("  %08x %s %s (rw=%s disp=%d)" % (va, mn, ops, rw, d))
say("初始化体窗修正（0x6f66cd60..0x6f66ce35 重扫）：")
for ln in body_lines(None, lo=0x6F66CD60, hi=0x6F66CE35, maxins=56):
    say(ln)
say("FUN_6f65aea0 体内 [ebx+0x150..0x18c] 区访问站（块尾段填充普查 disp 0x150..0x18c）：")
hits6 = disp_sites(0x6F65AEA0, tuple(range(0x150, 0x190, 4)), maxhit=30)
for va, mn, ops, rw, d in hits6:
    say("  %08x %s %s (rw=%s disp=0x%x)" % (va, mn, ops, rw, d))
say("  计 %d 站" % len(hits6))

say("── v4 终段：参数寄存器分配／多入口体后段／native 串／读方A·B vt 归属／0x184 收网 ──")
say("FUN_6f66c930 头段窗（0x6f66c930..0x6f66c9a0，参数→寄存器分配）：")
for ln in body_lines(0x6F66C930, hi=0x6F66C9A0, maxins=40):
    say(ln)
say("0x6f66cdbe 站窗（FUN_6f03f510 调用站上下文 ±0x40）：")
for ln in body_lines(None, lo=0x6F66CDBE - 0x40, hi=0x6F66CDD0, maxins=28)[-16:]:
    say(ln)
say("0x6f66cdb2 站窗（FUN_6f668680 调用站上下文 ±0x30）：")
for ln in body_lines(None, lo=0x6F66CDB2 - 0x30, hi=0x6F66CDC8, maxins=24)[-12:]:
    say(ln)
say("FUN_6f67a860 第二入口段（0x6f67a874..0x6f67a8f0）：")
for ln in body_lines(None, lo=0x6F67A874, hi=0x6F67A8F0, maxins=30):
    say(ln)
say("FUN_6f655db0 站窗（修址，0x6f655d88..0x6f655dc8）：")
for ln in body_lines(None, lo=0x6F655D88, hi=0x6F655DC8, maxins=20)[-12:]:
    say(ln)
say("FUN_6f1db100 native 注册串 string_at(0x6f96d3bc)=%r、0x6f96d3a8=%r、0x6f96d3d4=%r"
    % (string_at(0x6F96D3BC), string_at(0x6F96D3A8), string_at(0x6F96D3D4)))
say("读方A FUN_6f03ecf0：%s" % identity_of(0x6F03ECF0))
say("读写方B FUN_6f03ed10：%s" % identity_of(0x6F03ED10))
say("FUN_6f03ee00：%s" % identity_of(0x6F03EE00))
say("FUN_6f03ed40 core：%s" % identity_of(0x6F03ED40))
say("FUN_6f676f60（0xD0164/0xD015A 投遗体）身份：%s" % identity_of(0x6F676F60))
say("FUN_6f678740（0xD015A 投遗体·ReviveHero 后继）身份：%s" % identity_of(0x6F678740))
say("[reg+0x184]/[reg+0x188] disp32 写站全 .text 字节级普查：")
n184 = 0
for k in range(T_N - 8):
    b1 = seg[k + 1]
    if seg[k] == 0x89 and (b1 & 0xC7) == 0x80:
        d = struct.unpack_from("<I", seg, k + 2)[0]
        if d in (0x184, 0x188):
            va = T_VA + k
            say("  mov [reg+0x%x],r32 @ %08x host=%s" % (d, va, host_label(va)))
            n184 += 1
say("  计 %d 站" % n184)
say("slot3 分派臂解析（0xD019F）：选择子表 0x6f67304c+[id−0xd0146] → 跳转表 stub → 处理器")
for mid in (0xD019F, 0xD0164, 0xD015A, 0xD015E, 0xD0155):
    idx = mid - 0xD0146
    sel = seg[0x6F67304C - T_VA + idx]
    stub = struct.unpack_from("<I", seg, 0x6F672FE8 - T_VA + 4 * sel)[0]
    # stub 体找 jmp/首指令
    sl = body_lines(None, lo=stub, hi=stub + 8, maxins=3)
    say("  %x: sel=%d stub=%08x body=%s" % (mid, sel, stub, " | ".join(x.strip() for x in sl)))
say("v4 面①收尾：UNRESOLVED 站 prologue 回扫（55 8b ec）疑似宿主：")
for s in unver:
    k = data.rfind(b"\x55\x8b\xec", off(max(s - 0x600, T_VA)), off(s))
    cand = None
    while k is not None and k >= off(max(s - 0x600, T_VA)):
        va = T_VA + (k - T_RAW)
        fe = func_end(va)
        if fe and va <= s < fe:
            cand = va
            break
        nk = data.rfind(b"\x55\x8b\xec", off(max(s - 0x600, T_VA)), k)
        if nk == k or nk < off(max(s - 0x600, T_VA)):
            break
        k = nk
    say("  站 %08x 疑似宿主=%s" % (s, host_label(cand)))

say("FUN_6f67a860 三入口族调用方（0x6f67a860 条件置／0x6f67a874 清／0x6f67a880 置）：")
for tgt, tag in ((0x6F67A860, "条件置"), (0x6F67A874, "清"), (0x6F67A880, "置")):
    v5b = verified_sites(tgt)
    say("  %s FUN_%x：字节级 %d，验证 %d -> %s" % (tag, tgt, len(SITES.get(tgt, [])), len(v5b),
        " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(v5b)[:10])))
    for h in sorted({hh for _, hh in v5b})[:6]:
        say("    %s: %s" % (host_label(h), identity_of(h)))

say("── v5 补段：CreateUnit native 反查／类型表全 dump／FUN_6f65b3c0／0xd019f 站窗／读档重建实参形 ──")


def find_native_arm(name):
    """native 名串 VA→注册站（mov edx,串VA + mov ecx,fn 对）→fn。"""
    o = off(0)
    # 找串 VA：扫 .rdata
    rd = [s for s in SECS if s[0] == ".rdata"][0]
    _, RVA, RVZ, RRAW, RRS = rd
    rseg = data[RRAW:RRAW + min(RVZ, RRS)]
    pat = name.encode() + b"\0"
    va_hits = []
    j = rseg.find(pat)
    while j >= 0:
        va_hits.append(RVA + j)
        j = rseg.find(pat, j + 1)
    arms = []
    for sv in va_hits:
        needle = struct.pack("<I", sv)
        j = seg.find(needle)
        while j >= 0:
            va = T_VA + j
            # 前一条 mov edx,imm（BA xx）或本条 mov ecx,imm（B9 xx）：BA 在 -6，B9 在本条
            b6 = bytes_at(va - 6, 6)
            b5 = bytes_at(va, 5)
            if b6 and b6[0] == 0xBA and struct.unpack_from("<I", b6, 1)[0] == sv and b5 and b5[0] == 0xB9:
                arms.append((va, struct.unpack_from("<I", b5, 1)[0]))
            j = seg.find(needle, j + 1)
    return va_hits, arms


for nm in ("CreateUnit", "CreateCorpse", "CreateUnitAtLoc", "CreateUnitByName", "CreateUnitAtLocByName", "ReviveHero"):
    hits, arms = find_native_arm(nm)
    say("native %r 串 VA=%s 臂=%s" % (nm, " ".join("%08x" % h for h in hits[:3]),
                                       " ".join("%08x@%08x" % (fn, site) for site, fn in arms[:3])))
    for site, fn in arms[:3]:
        chain = verified_sites(fn)
        say("  臂 FUN_%x E8 方：%s" % (fn, " ".join("%s@%08x" % (host_label(hh), ss) for ss, hh in sorted(chain)[:10])))
        # 臂体线性 call 链一跳（找 FUN_6f65a140/FUN_6f630f20 途径）
        lc = linear_calls(fn)
        deep = [t for t in lc.values() if t in (0x6F65A140, 0x6F630F20)]
        mid = [t for t in lc.values() if verified_sites(t)]
        say("    臂内直调 FUN_6f65a140/6f630f20：%s" % (" ".join("%08x" % t for t in deep) or "（无）"))
say("FUN_6f5afde0 体头窗（≤16 ins）：")
for ln in body_lines(0x6F5AFDE0, maxins=16):
    say(ln)
say("FUN_6f5afde0 身份：%s" % identity_of(0x6F5AFDE0))
say("类型查表 0x6f6686c0 64 项（类型 id→选择子）＋跳转表 0x6f6686ac→N 值：")
tbl_sel = [seg[0x6F6686C0 - T_VA + k] for k in range(64)]
say("  选择子表=%s" % " ".join("%d" % v for v in tbl_sel))
say("FUN_6f65b3c0 体（≤40 ins）：")
for ln in body_lines(0x6F65B3C0, maxins=40):
    say(ln)
say("0xd019f 站窗 0x6f5cb5eb±0x18：")
for ln in body_lines(None, lo=0x6F5CB5EB - 0x18, hi=0x6F5CB5F5, maxins=16)[-8:]:
    say(ln)
say("0xd019f 站窗 0x6f6bb502±0x18：")
for ln in body_lines(None, lo=0x6F6BB502 - 0x18, hi=0x6F6BB510, maxins=16)[-8:]:
    say(ln)
say("FUN_6f3613d0 体内 call [reg+0x1ac] 形站（读档重建实参形）：")
pos = off(0x6F3613D0)
endr = func_end(0x6F3613D0)
while pos is not None and endr is not None and pos < off(endr):
    ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
    if ins is None:
        break
    if ins.mnemonic == "call" and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_MEM \
            and ins.operands[0].mem.disp == 0x1AC:
        say("  %08x call %s" % (ins.address, ins.op_str))
    pos += ins.size
say("FUN_6f5b94b0 体头窗（≤14 ins）：")
for ln in body_lines(0x6F5B94B0, maxins=14):
    say(ln)

say("v5b：native 串 dword 引用站窗（注册形不拘对——扫全节引用 'CreateUnit'/'CreateCorpse' 串 VA）：")
for sv, nm in ((0x6F969E48, "CreateUnit"), (0x6F969EE8, "CreateCorpse"), (0x6F969EA0, "CreateUnitAtLoc")):
    for site, sname in dw_refs(sv, (".text", ".data", ".rdata")):
        say("  %r 串引用 %s@%08x host=%s" % (nm, sname, site, host_label(site) if sname == ".text" else "-"))
        if sname == ".text":
            for ln in body_lines(None, lo=site - 0x14, hi=site + 0x14, maxins=16)[-10:]:
                say("    " + ln)

say("v5c：CreateUnit/CreateCorpse native 臂体内调用链（→FUN_6f65a140/6f630f20 途径）：")
for fn, nm in ((0x6F1DEEF0, "CreateUnit"), (0x6F1DDAB0, "CreateCorpse"), (0x6F70A0C0, "CreateUnit@WE")):
    lc = linear_calls(fn)
    hits = [(s, t) for s, t in sorted(lc.items()) if t in (0x6F65A140, 0x6F630F20)]
    say("native %r 臂 FUN_%x：直调命中 %s" % (nm, fn, " ".join("%08x->%x" % (s, t) for s, t in hits) or "（无）"))
say("臂薄壳链走向（E8 逐层，≤7 层负观察）：CreateUnit 0x6f1deef0→{0x6f1fba70→0x6f154d30→{0x6f77167f,0x6f7712e0},"
    " 0x6f1d03d0→0x6f1c3200→{0x6f1c1380,0x6f268720}}；CreateCorpse 0x6f1ddab0→0x6f1d03d0（同上支）——"
    "静态 E8 直调 7 层内不见 FUN_6f65a140/FUN_6f630f20（创建核连通经回调/间接面，未闭合＝登记）")
check(not any(t in (0x6F65A140, 0x6F630F20)
              for lc2 in (linear_calls(f) for f in (0x6F1DEEF0, 0x6F1DDAB0, 0x6F70A0C0))
              for t in lc2.values()),
      "C9 CreateUnit/CreateCorpse 注册臂体内零直调 FUN_6f65a140/6f630f20（薄壳链负观察）")

say("")
say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
if COUNT[1]:
    print("\n".join(OUT))
    raise SystemExit("FAIL %d" % COUNT[1])
blob = ("\n".join(OUT) + "\n").encode("utf-8")
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(blob)
    print("--write 落盘 %d B" % len(blob))
elif "--check" in sys.argv:
    if open(SUMMARY, "rb").read() != blob:
        raise SystemExit("--check 不一致")
    print("--check 逐字节一致")
else:
    print("\n".join(OUT))
