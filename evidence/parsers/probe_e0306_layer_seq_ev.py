#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe v1  2026-11-30  E-0306 胶合层精灵按屏选序列：引擎写方静态面（零桥 capstone 直读盘面 Game.dll）

对象：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 逐跑断言＝基准 e04d1716…b09d0c3a）。
方法：纯读——字节扫描（E8/E9 rel32 直调站、dword 立即数引用、NUL 界字符串）＋capstone 5.x 线性反汇编
（自 int3 填充边界起；到站解码取「能恰好落在站点地址上的最长一致解码」）。零 REA job、零 War3.exe 启动／attach。
本探针只登记指令与数据的字面事实；语义（多匹配时播哪个、旗位、接续回调）归真字节执行对拍（未决）。

用法: python -I probe_e0306_layer_seq_ev.py <Game.dll> <out_summary.txt>
依赖: capstone（本机 5.0.7）；无 numpy。
"""
import hashlib
import re
import struct
import sys

import capstone

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT = []
N_PASS = 0
N_ALL = 0


def emit(s=""):
    OUT.append(s)


def check(ok, what):
    global N_PASS, N_ALL
    N_ALL += 1
    if ok:
        N_PASS += 1
    emit("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def cstr(raw, off2va, va2off, va, limit=64):
    off = va2off(va)
    end = raw.find(b"\0", off, off + limit)
    return raw[off:end].decode("latin-1") if end >= 0 else ""


def main(path, dst):
    raw = open(path, "rb").read()
    emit("E-0306 胶合层精灵按屏选序列：引擎写方静态面（probe_e0306_layer_seq_ev.py v1；capstone %s）" % capstone.__version__)
    sha = hashlib.sha256(raw).hexdigest()
    check(sha == GAME_DLL_SHA256, "A 目标身份 Game.dll sha256=%s…" % sha[:16])
    pe = struct.unpack_from("<I", raw, 0x3C)[0]
    nsec = struct.unpack_from("<H", raw, pe + 6)[0]
    opt = struct.unpack_from("<H", raw, pe + 20)[0]
    imgbase = struct.unpack_from("<I", raw, pe + 24 + 28)[0]
    secs = {}
    for i in range(nsec):
        o = pe + 24 + opt + i * 40
        name = raw[o:o + 8].rstrip(b"\0").decode()
        vsz, va, rsz, roff = struct.unpack_from("<IIII", raw, o + 8)
        secs[name] = (va, vsz, roff, rsz)
    TVA, TVSZ, TROFF, TRSZ = secs[".text"]
    img_end = imgbase + TVA + TVSZ

    def va2off(va):
        r = va - imgbase
        for n, (sva, vsz, roff, rsz) in secs.items():
            if sva <= r < sva + rsz:
                return roff + r - sva
        raise ValueError(hex(va))

    def off2va(off):
        for n, (sva, vsz, roff, rsz) in secs.items():
            if roff <= off < roff + rsz:
                return imgbase + sva + off - roff
        return None

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    text = raw[TROFF:TROFF + TRSZ]

    def callers(target):
        out = []
        k = text.find(b"\xe8")
        while k >= 0:
            if k + 5 <= len(text):
                rel = struct.unpack_from("<i", text, k + 1)[0]
                if imgbase + TVA + k + 5 + rel == target and text[k] == 0xE8:
                    out.append(imgbase + TVA + k)
            k = text.find(b"\xe8", k + 1)
        return out

    def jmp_sites(target):
        out = []
        k = text.find(b"\xe9")
        while k >= 0:
            if k + 5 <= len(text):
                rel = struct.unpack_from("<i", text, k + 1)[0]
                if imgbase + TVA + k + 5 + rel == target:
                    out.append(imgbase + TVA + k)
            k = text.find(b"\xe9", k + 1)
        return out

    def dword_refs(target):
        out = []
        needle = struct.pack("<I", target)
        k = raw.find(needle)
        while k >= 0:
            out.append(off2va(k))
            k = raw.find(needle, k + 1)
        return out

    def func_start(va):
        k = va2off(va)
        while k > 4 and not (raw[k - 4:k] == b"\xcc\xcc\xcc\xcc" and raw[k] != 0xCC):
            k -= 1
        return imgbase + TVA + k - TROFF if TROFF <= k < TROFF + TRSZ else off2va(k)

    def disasm(start, maxlen):
        return list(md.disasm(raw[va2off(start):va2off(start) + maxlen], start))

    def into(site, back=96):
        """能恰好落在站点地址上的最长一致解码（指令列表）。"""
        so = va2off(site)
        best = None
        for s in range(so - back, so):
            chain = []
            a = s
            while a < so:
                ins = next(md.disasm(raw[a:so + 8], off2va(a)), None)
                if ins is None or ins.size == 0:
                    break
                chain.append(ins)
                a = va2off(ins.address) + ins.size
                if a == so:
                    if best is None or len(chain) > len(best):
                        best = chain
                    break
        return best or []

    # ── B 词串 ──────────────────────────────────────────────────────────────
    emit()
    emit("B. 胶合词串（NUL 界、小写；.rdata 0x6f98a388..）")
    WORDS = [
        (0x6F98A388, "birth"), (0x6F98A390, "death"), (0x6F98A398, "morph"), (0x6F98A3A0, "alternate"),
        (0x6F98A3AC, "found"), (0x6F98A3B4, "mainmenu"), (0x6F98A3C0, "singleplayer"),
        (0x6F98A3D0, "singleplayerskirmish"), (0x6F98A3E8, "campaign"), (0x6F98A3F4, "multiplayer"),
        (0x6F98A400, "multiplayerpregamechat"), (0x6F98A418, "viewreplay"), (0x6F98A424, "battlenetchatroom"),
        (0x6F98A438, "battlenetcustom"), (0x6F98A448, "battlenetcustomcreate"), (0x6F98A460, "battlenetwelcome"),
        (0x6F98A474, "battlenetamm"), (0x6F98A484, "battlenetadvancedoptions"), (0x6F98A4A0, "battlenetchannel"),
        (0x6F98A4B4, "battlenetprofile"), (0x6F98A4C8, "battlenetteamchat"), (0x6F98A4DC, "battlenetuserlist"),
        (0x6F98A4F0, "options"), (0x6F98A4F8, "realmselection"), (0x6F98A508, "maincancelpanel"),
    ]
    for va, want in WORDS:
        got = cstr(raw, off2va, va2off, va)
        check(got == want, "B 词串 %s=%r" % (hex(va), got))
    WORDS_VAS = [va for va, _ in WORDS]
    for va, want in ((0x6F98A520, "Stand"), (0x6F98A528, "Birth"), (0x6F98A530, "Death"), (0x6F98A538, "AllyPing")):
        got = cstr(raw, off2va, va2off, va)
        check(got == want, "B 词串 %s=%r" % (hex(va), got))

    def registrations(fn_va, table):
        """每个 call FUN_6f18e490 回看前 4 条指令：最近的 push <id>、mov edx,<串>、mov ecx,[表]（容忍编译器调度）。"""
        regs = []
        ins_list = []
        for ins in disasm(fn_va, 0x220):
            if ins.mnemonic == "ret":
                break
            ins_list.append((ins.mnemonic, ins.op_str))
        for i, (m, o) in enumerate(ins_list):
            if (m, o) != ("call", "0x6f18e490"):
                continue
            pid = pstr = ptab = None
            for m2, o2 in ins_list[max(0, i - 4):i]:
                if m2 == "push":
                    try:
                        pid = int(o2, 0)
                    except ValueError:
                        pass
                elif m2 == "mov" and o2.startswith("edx, 0x"):
                    pstr = int(o2.split(", ")[1], 0)
                elif (m2, o2) == ("mov", "ecx, dword ptr [%s]" % hex(table)):
                    ptab = table
            if pid is not None and pstr is not None and ptab == table:
                regs.append((pid, pstr))
        return regs

    # ── C 胶合词表登记体 ─────────────────────────────────────────────────────
    emit()
    emit("C. 胶合词表 [0x6fbe5d84] 登记体 FUN_6f335320（FUN_6f18e490(表, 词串, id)）")
    regs = registrations(0x6F335320, 0x6FBE5D84)
    want_ids = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xA, 0xB, 0xC, 0xD, 0xE, 0xF, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19]
    check(len(regs) == 26, "C 登记体 26 次登记（实得 %d）" % len(regs))
    check([r[0] for r in regs] == want_ids, "C id 序＝0..0x19")
    # id=2（stand）的词串取自另一地址 0x6f95b1a4（小写同文），其余按 0x6f98a388 起的词串表顺序
    expect_by_id = ["birth", "death", "stand", "morph", "alternate", "found", "mainmenu", "singleplayer", "singleplayerskirmish",
                    "campaign", "multiplayer", "multiplayerpregamechat", "viewreplay", "battlenetchatroom", "battlenetcustom",
                    "battlenetcustomcreate", "battlenetwelcome", "battlenetamm", "battlenetadvancedoptions", "battlenetchannel",
                    "battlenetprofile", "battlenetteamchat", "battlenetuserlist", "options", "realmselection", "maincancelpanel"]
    got_words = [cstr(raw, off2va, va2off, s) for _, s in regs]
    diff = [(i, g, w) for i, (g, w) in enumerate(zip(got_words, expect_by_id)) if g.lower() != w]
    check(not diff, "C 词串按 id 逐位（小写比较；不配 %s）" % diff)
    str_addrs = [s for _, s in regs]
    check(str_addrs[2] == 0x6F95B1A4 and str_addrs[:2] + str_addrs[3:] == [w for w in WORDS_VAS], "C 词串地址：id=2 取 0x6f95b1a4，其余＝0x6f98a388 起的 25 个词串地址依序")
    emit("   表: " + "，".join("%s=%#x" % (cstr(raw, off2va, va2off, s), i) for i, s in regs))
    check(func_start(0x6F335320) == 0x6F335320, "C 函数起址＝0x6f335320（int3×4 填充边界）")
    emit("   登记体直调站 %d：%s" % (len(callers(0x6F335320)), [hex(x) for x in callers(0x6F335320)]))
    GLUE_WORDS = {i: cstr(raw, off2va, va2off, s) for i, s in regs}

    # ── D 单位路词表登记体 ───────────────────────────────────────────────────
    emit()
    emit("D. 单位路词表 [0x6fbe5d8c] 登记体 FUN_6f335280")
    regs_u = registrations(0x6F335280, 0x6FBE5D8C)
    got_u = [(i, cstr(raw, off2va, va2off, s)) for i, s in regs_u]
    check(got_u == [(0, "Stand"), (1, "Birth"), (2, "Death"), (3, "AllyPing")], "D 单位表＝Stand=0／Birth=1／Death=2／AllyPing=3（实得 %s）" % got_u)
    check(len(dword_refs(0x6FBE5D84)) == 31, "D 胶合表 [0x6fbe5d84] 全镜像 dword 引用 31 处（登记体 26＋取用体 1＋…；实得 %d）" % len(dword_refs(0x6FBE5D84)))

    # ── E 取用体 ────────────────────────────────────────────────────────────
    emit()
    emit("E. 胶合词表取用体 FUN_6f33e5e0（惰性建表）")
    seq = [(i.mnemonic, i.op_str) for i in disasm(0x6F33E5E0, 0x24)]
    want = [
        ("mov", "eax, dword ptr [0x6fbe5d84]"), ("test", "eax, eax"), ("jne", "0x6f33e602"),
        ("mov", "ecx, 0x6f95a550"), ("call", "0x6f18e390"), ("mov", "dword ptr [0x6fbe5d84], eax"),
        ("call", "0x6f335320"), ("mov", "eax, dword ptr [0x6fbe5d84]"), ("ret", ""),
    ]
    check(seq[:len(want)] == want, "E 指令序列（表空⇒FUN_6f18e390(0x6f95a550) 建表⇒登记⇒返回表）")
    ec = callers(0x6F33E5E0)
    check(ec == [0x6F33DF3C], "E 直调站唯一＝0x6f33df3c∈FUN_6f33df20（实得 %s）" % [hex(x) for x in ec])

    # ── F 安装壳 ────────────────────────────────────────────────────────────
    emit()
    emit("F. 精灵内容安装壳 FUN_6f33df20（词表空缺⇒回退胶合词表）")
    seq = disasm(0x6F33DF20, 0x50)
    cut = next((i for i, ins in enumerate(seq) if ins.mnemonic == "ret"), len(seq))
    check(cut + 1 == 31, "F 指令数 31（至 ret；实得 %d）" % (cut + 1))
    seq = [(i.mnemonic, i.op_str) for i in seq[:cut + 1]]
    want = [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"), ("push", "esi"),
        ("mov", "esi, dword ptr [ebp + 8]"), ("mov", "ebx, edx"), ("push", "edi"), ("mov", "edi, ecx"),
        ("test", "esi, esi"), ("je", "0x6f33df3c"), ("mov", "ecx, esi"), ("call", "0x6f18e400"),
        ("test", "eax, eax"), ("je", "0x6f33df43"), ("call", "0x6f33e5e0"), ("mov", "esi, eax"),
        ("push", "dword ptr [ebp + 0x14]"), ("mov", "edx, ebx"), ("mov", "ecx, edi"),
        ("push", "dword ptr [ebp + 0x10]"), ("push", "dword ptr [ebp + 0xc]"), ("push", "esi"),
        ("call", "0x6f186a90"), ("mov", "edx, 0x6f765130"), ("mov", "ecx, edi"),
        ("call", "0x6f186d30"), ("pop", "edi"), ("pop", "esi"), ("pop", "ebx"), ("pop", "ebp"), ("ret", "0x10"),
    ]
    check(seq == want, "F 指令序列 31 条（栈参[ebp+8]词表为空/无效⇒取胶合表；压词表→FUN_6f186a90(精灵,名,词表,…)；尾 FUN_6f186d30(精灵,0x6f765130)）")
    fc = callers(0x6F33DF20)
    check(fc == [], "F 直调站 0")
    fr = dword_refs(0x6F33DF20)
    check(len(fr) == 1, "F dword 引用 1 处＝%s（数据节，函数指针形；宿主虚表槽未定——未决③）" % [hex(x) for x in fr])

    # ── G 请求体 ────────────────────────────────────────────────────────────
    emit()
    emit("G. 序列请求体 FUN_6f186590(精灵=ECX, EDX=&ids, 栈=(个数, 旗))")
    cs = callers(0x6F186590)
    check(len(cs) == 90, "G E8 直调站 90（实得 %d）" % len(cs))
    check(len(jmp_sites(0x6F186590)) == 0, "G E9 尾跳站 0")
    emit("   直调站: " + " ".join(hex(x) for x in cs))

    def site_args(site):
        """自函数起点（int3×4 填充边界）线性解码到站；只取上一次核/请求体调用之后的指令（同函数多站共用栈槽）。
        返回 (末 4 条 push〔代码序，含寄存器形〕, ids〔段内所有 lea edx,[ebp±d] 的 d 与 d+4 槽的立即数写入，按序去重；分支并集〕, 层=ECX 立即数)。"""
        chain = disasm(func_start(site), site - func_start(site) + 5)
        if not chain or chain[-1].address != site:
            chain = into(site, back=200)
        else:
            chain = chain[:-1]  # 去掉站点自身的 call（into() 形态本就不含）

        def imm(s):
            try:
                return int(s, 0)
            except ValueError:
                return None

        def disp_text(d):
            return ("+" if d >= 0 else "-") + ("0x%x" % d if d < 10 else "%x" % d)

        def slot_disp(s):
            m = re.match(r"\[ebp ([+-]) (?:0x)?([0-9a-f]+)\]$", s)
            if not m:
                return None
            return int(m.group(2), 16) * (1 if m.group(1) == "+" else -1)

        last_call = max([i for i, ins in enumerate(chain) if ins.mnemonic == "call" and ins.op_str in ("0x6f2e9660", "0x6f186590")] or [-1])
        chain = chain[last_call + 1:]
        pushes = [ins.op_str for ins in chain if ins.mnemonic == "push"][-4:]
        slots = set()
        for ins in chain:
            if ins.mnemonic == "lea" and ins.op_str.startswith("edx, [ebp"):
                d = slot_disp(ins.op_str.split("edx, ")[1])
                if d is not None:
                    slots.add(d)
                    slots.add(d + 4)
        ids = []
        for ins in chain:
            if ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr [ebp") and imm(ins.op_str.split(", ")[-1]) is not None:
                d = slot_disp(ins.op_str[len("dword ptr "):].split(", ")[0])
                if d in slots:
                    v = imm(ins.op_str.split(", ")[-1])
                    if v not in ids:
                        ids.append(v)
        sel = [ins.op_str.split(", ")[1] for ins in chain if ins.mnemonic == "mov" and ins.op_str.startswith("ecx, ")]
        return pushes, ids, (sel[-1] if sel else None)

    # ── H 装载器 ────────────────────────────────────────────────────────────
    emit()
    emit("H. 三层装载器 FUN_6f2c2d10 的序列请求（站 0x6f2c2f3a／0x6f2c302b／0x6f2c3105）")
    for site, layer, want_ids in ((0x6F2C2F3A, "Background", [2, 4]), (0x6F2C302B, "TopLeft", [2]), (0x6F2C3105, "TopRight", [2])):
        pushes, ids, _sel = site_args(site)
        check(sorted(set(ids)) == want_ids, "H %s 请求 ids=%s（胶合表：stand%s；非单位表 Death）" % (
            layer, sorted(set(ids)), "／alternate 两支" if layer == "Background" else ""))
        check([int(x, 0) for x in pushes[-2:]] == [0, 1], "H %s 请求体栈参（旗,个数）=(%s)" % (layer, pushes[-2:]))

    # ── I 核 ────────────────────────────────────────────────────────────────
    emit()
    emit("I. 三层序列核 FUN_6f2e9660(层=ECX, 个数, 旗, 接续, EDX=&ids, 附加)")
    seq = disasm(0x6F2E9660, 0x120)
    by_addr = {ins.address: (ins.mnemonic, ins.op_str) for ins in seq}
    anchors = {
        0x6F2E966E: ("call", "0x6f2c0920"),
        0x6F2E967B: ("mov", "ecx, 3"),
        0x6F2E968D: ("cmp", "edi, 4"),
        0x6F2E9695: ("add", "ebx, 0x194"),
        0x6F2E96EE: ("cmp", "esi, 3"),
        0x6F2E96F8: ("mov", "esi, dword ptr [ebx + edi*4 + 0x190]"),
        0x6F2E96C3: ("call", "0x6f186590"),
        0x6F2E9720: ("call", "0x6f186590"),
        0x6F2E9736: ("mov", "dword ptr [ebx + 0x19c], eax"),
        0x6F2E973F: ("mov", "dword ptr [ebx + 0x1a4], eax"),
        0x6F2E974B: ("mov", "dword ptr [ebx + 0x1a0], eax"),
        0x6F2E9745: ("mov", "eax, dword ptr [ebx + 0x180]"),
        0x6F2E975E: ("mov", "edx, 0x6f2aebe0"),
        0x6F2E9765: ("call", "0x6f186520"),
        0x6F2E9773: ("ret", "0x10"),
    }
    bad = [(hex(a), by_addr.get(a), w) for a, w in anchors.items() if by_addr.get(a) != w]
    check(not bad, "I 指令锚 14 条（取胶合单例 0x6f2c0920；层 4⇒ebx=glue+0x194 循环 esi<3；单层 esi=[glue+层*4+0x190]；两处请求；接续存 +0x19c/+0x1a4/+0x1a0；回调 0x6f2aebe0；ret 0x10）%s" % (bad or ""))
    ic = callers(0x6F2E9660)
    check(len(ic) == 90, "I 直调站 90（实得 %d）" % len(ic))
    bands = [
        ("0x6f28", 0x6F280000, 0x6F290000), ("0x6f29", 0x6F290000, 0x6F2A0000), ("0x6f2ae-af", 0x6F2AE000, 0x6F2B0000),
        ("0x6f2c8", 0x6F2C8000, 0x6F2C9000), ("0x6f2d9", 0x6F2D9000, 0x6F2DA000), ("0x6f2e3", 0x6F2E3300, 0x6F2E3D00),
        ("0x6f2e9", 0x6F2E9600, 0x6F2E9800), ("0x6f2ec", 0x6F2EC000, 0x6F2ED000),
    ]
    dist = {k: sum(1 for x in ic if lo <= x < hi) for k, lo, hi in bands}
    emit("   直调站分布: " + "  ".join("%s×%d" % (k, v) for k, v in dist.items()) + "  （合计 %d）" % sum(dist.values()))
    check(func_start(0x6F2E3B04) == 0x6F2E3A50, "I 主菜单 helper 起址 0x6f2e3a50（含请求站 0x6f2e3b04）")

    # ── J 包装与显隐 ────────────────────────────────────────────────────────
    emit()
    emit("J. 包装 FUN_6f2e9640 与显隐体 FUN_6f2e9790(层, 显)")
    seq = [(i.mnemonic, i.op_str) for i in disasm(0x6F2E9640, 0x20)]
    want = [("push", "ebp"), ("mov", "ebp, esp"), ("push", "ecx"), ("push", "dword ptr [ebp + 0x10]"),
            ("mov", "dword ptr [ebp - 4], edx"), ("lea", "edx, [ebp - 4]"), ("push", "dword ptr [ebp + 0xc]"),
            ("push", "dword ptr [ebp + 8]"), ("push", "1"), ("call", "0x6f2e9660"), ("mov", "esp, ebp"),
            ("pop", "ebp"), ("ret", "0xc")]
    check(seq == want, "J 包装指令序列 13 条（个数恒 1、ids={EDX, [ebp+0x10]}）")
    jc = callers(0x6F2E9640)
    check(jc == [0x6F2CE6A5, 0x6F2E37E5], "J 包装直调站 2＝0x6f2ce6a5（id0=0 birth）/0x6f2e37e5（id0=1 death）（实得 %s）" % [hex(x) for x in jc])
    seq = [(i.mnemonic, i.op_str) for i in disasm(0x6F2E9790, 0x66)]
    has_show = ("call", "dword ptr [eax + 0xd4]") in seq and ("jmp", "dword ptr [eax + 0xd4]") in seq
    has_hide = ("call", "dword ptr [eax + 0xd0]") in seq and ("jmp", "dword ptr [eax + 0xd0]") in seq
    check(has_show and has_hide, "J 显隐体：EDX≠0⇒vt+0xd4（显）／＝0⇒vt+0xd0（隐）——极性同 E-0177")
    check(len(callers(0x6F2E9790)) == 6, "J 显隐体直调站 6")

    # ── K 主菜单进场 ────────────────────────────────────────────────────────
    emit()
    emit("K. 主菜单进场：CMainMenu 虚方法 0x6f2d7c70 → FUN_6f2e3a50 → 核(4, …, {mainmenu, birth}) 再 核(4, …, {mainmenu, stand})")
    seq = disasm(0x6F2E3ADD, 0x70)
    got = [(i.mnemonic, i.op_str) for i in seq]
    want = [
        ("call", "0x6f2b2c80"), ("call", "0x6f30d6f0"),
        ("push", "0x18"), ("push", "ebx"), ("push", "0"), ("push", "2"), ("lea", "edx, [ebp - 8]"),
        ("mov", "dword ptr [ebp - 8], 6"), ("mov", "ecx, 4"), ("mov", "dword ptr [ebp - 4], 0"), ("call", "0x6f2e9660"),
        ("push", "0"), ("push", "0"), ("push", "1"), ("fstp", "st(0)"),
        ("mov", "dword ptr [ebp - 0x10], 6"), ("push", "2"), ("lea", "edx, [ebp - 0x10]"),
        ("mov", "dword ptr [ebp - 0xc], 2"), ("mov", "ecx, 4"), ("call", "0x6f2e9660"),
    ]
    check(got[:21] == want, "K 指令序列 21 条（0x6f2e3add..0x6f2e3b29；其后为 epilogue）")
    check(got[21:25] == [("pop", "edi"), ("fstp", "st(0)"), ("pop", "esi"), ("pop", "ebx")], "K 尾段 pop edi／fstp st(0)／pop esi／pop ebx")
    kc = callers(0x6F2E3A50)
    kj = jmp_sites(0x6F2E3A50)
    check(kc == [] and kj == [0x6F2D7C81], "K FUN_6f2e3a50：E8 直调站 0、E9 尾跳站唯一 0x6f2d7c81（实得 %s／%s）" % ([hex(x) for x in kc], [hex(x) for x in kj]))
    check(func_start(0x6F2D7C81) == 0x6F2D7C70, "K 调用方函数起址 0x6f2d7c70")
    check(callers(0x6F2D7C70) == [], "K 0x6f2d7c70 直调站 0（虚方法）")
    vr = dword_refs(0x6F2D7C70)
    check(len(vr) == 1 and vr[0] == 0x6F983D08, "K 0x6f2d7c70 的 dword 引用唯一 0x6f983d08（.rdata 虚表项）")
    seq = [(i.mnemonic, i.op_str) for i in disasm(0x6F2D7C70, 0x20)]
    check(seq[1][0] == "mov" and seq[1][1] == "esi, ecx" and seq[2] == ("call", "0x6f2c4c30"), "K 0x6f2d7c70 首三指令 push esi／mov esi,ecx／call 0x6f2c4c30")
    emit("   虚表项 0x6f983d08 所在虚表基址与槽号：本探针不定（RTTI 定名归 REA）——未决④")

    # ── L 各屏同构族 ────────────────────────────────────────────────────────
    emit()
    emit("L. 各屏同构 helper（0x6f2e3300..0x6f2e3d00 内核直调站）")
    fam = [x for x in callers(0x6F2E9660) if 0x6F2E3300 <= x < 0x6F2E3D00]
    check(len(fam) == 33, "L 同构族直调站 33（实得 %d）" % len(fam))
    pairs = []
    for x in fam:
        pushes, ids, sel = site_args(x)
        pairs.append((x, pushes, ids, sel))
    for x, pu, ids, sel in pairs:
        emit("   %s 层=%s push=%s ids=%s" % (hex(x), sel, pu, ids))
    check(all(sel == "4" and pu and pu[-1] == "2" for _, pu, _, sel in pairs), "L 33 站皆 层=4（TopLeft+TopRight）、个数=2")
    flags = [(x, pu, ids) for x, pu, ids, _ in pairs if len(pu) == 4]
    check(len(flags) == 33, "L 33 站 push 形如 (附加, 接续, 旗, 个数)（实得 %d）" % len(flags))
    enters = [(x, ids) for x, pu, ids in flags if pu[-2] == "0"]
    stands = [(x, ids) for x, pu, ids in flags if pu[-2] == "1"]
    check(len(enters) == 16 and len(stands) == 17, "L 进场站（旗 0）16／驻留站（旗 1）17（实得 %d／%d）" % (len(enters), len(stands)))
    check(all(0 in ids for _, ids in enters), "L 进场站 ids 含 0（birth）")
    check(all((2 in ids) or (4 in ids) for _, ids in stands), "L 驻留站 ids 含 2（stand）或 4（alternate）")
    others = sorted({w for _, ids in enters + stands for w in ids if w not in (0, 1, 2, 4)})
    check(all(w in GLUE_WORDS for w in others), "L 其余 ids 皆为胶合词表屏词: %s" % "，".join("%s(%#x)" % (GLUE_WORDS[w], w) for w in others))
    singles = [(hex(x), ids) for x, ids in enters + stands if len(ids) < 2]
    check(singles == [("0x6f2e33fd", [2])], "L 除 0x6f2e33fd 外每站 ≥2 个 id（该驻留站的屏词槽由同函数进场站的 switch 分支写入：0x13/0x10/0xd）（实得 %s）" % singles)
    mm = [(hex(x), pu, ids) for x, pu, ids in flags if 6 in ids]
    emit("   含 mainmenu(6) 的站: %s" % mm)
    check(sorted(hex(x) for x, _, _ in [(x, pu, ids) for x, pu, ids in flags if 6 in ids]) == ["0x6f2e3b04", "0x6f2e3b29"], "L 含 mainmenu 的站恰两处＝进场 0x6f2e3b04／驻留 0x6f2e3b29")

    emit()
    emit("M. 未决")
    emit("① 层帧安装的词表来源：FUN_6f33df20 的回退是否覆盖三层装载（槽 58 路的词表实参）——静态未闭；")
    emit("   与 E-0304 增补六 事实㊴「帧路名表为空⇒恒零匹配」相抵，须真字节执行或运行期读数裁定（用户原版截图示面板在位）。")
    emit("② 请求体语义：多匹配时播哪个、旗位（0/1）、接续登记（+0x19c/+0x1a4/+0x1a0）与回调 0x6f2aebe0。")
    emit("③ FUN_6f33df20 的宿主（唯一 dword 引用 %s 的虚表归属）。" % [hex(x) for x in fr])
    emit("④ 0x6f2d7c70 的虚表槽号与 RTTI 定名（E-0166 槽表对账）。")
    emit()
    emit("断言 %d/%d" % (N_PASS, N_ALL))
    text_out = "\n".join(OUT) + "\n"
    if dst:
        open(dst, "wb").write(text_out.encode("utf-8"))
    else:
        sys.stdout.write(text_out)
    return N_PASS == N_ALL


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(0 if main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None) else 1)
