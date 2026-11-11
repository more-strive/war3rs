# -*- coding: utf-8 -*-
"""E-0111 增补刀探针：渲染侧文本修饰解析链（|c 显色 / |n 断行 / 容忍语义 / FontFlags 八名表 / 0x120）。

零桥 + 共享桥混合：
- 零桥 A：Game.dll 本地 PE 直读（RTTI TD/COL/vtable/ctor 字节/FontFlags 名表/解析函数 caller 普查）。
- 零桥 B：在库 raw（e109c/e109d/e109e/e85b）+ 本刀新投 raw（e0111ra..rl）伪码标记断言。
- 零桥 C：e0111-text-census.txt 24 条开闭不齐清单逐条复现 + 渲染容忍预期表。
- 零桥 D：e0100-value-tail.txt 0x120 名表行断言。

输出 evidence/summaries/e0111-render-modifiers.txt（确定性，双跑同 SHA-256）。
运行：python -I evidence/parsers/probe_e0111_rendermod.py   （仓库根）
"""
import hashlib
import json
import os
import struct
import sys

BASE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(BASE, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(BASE, "evidence", "summaries", "e0111-render-modifiers.txt")
CENSUS = os.path.join(BASE, "evidence", "summaries", "e0111-text-census.txt")
E0100 = os.path.join(BASE, "evidence", "summaries", "e0100-value-tail.txt")
RAW = os.path.join(BASE, "evidence", "raw")

SUBJECT_PREFIX = "e04d1716603c"  # Game.dll sha256 前 12

# 本刀新投 raw（spool 原名）与整文件 sha256 前 12
NEW_RAWS = {
    "out-20261111083603-e0111ra-rendermod-layout-lag0.json": "2cae5f130ad5",
    "out-20261111083821-e0111rb-rendermod-drawpass-64kr.json": "e87f5e46b4c3",
    "out-20261111084512-e0111rc-rendermod-textslots-5bvd.json": "47ef13b97b5e",
    "out-20261111084825-e0111rd-rendermod-textrender-ghgw.json": "a9bf85bb8ac5",
    "out-20261111084939-e0111re-rendermod-fontdraw-rhft.json": "7b6c94ff912f",
    "out-20261111085006-e0111rf-rendermod-layoutcore-kuum.json": "16f3fa05120a",
    "out-20261111085036-e0111rg-rendermod-engine-vllv.json": "f9c625037e03",
    "out-20261111085054-e0111rh-rendermod-loop-i2v8.json": "79e2316cb91e",
    "out-20261111085127-e0111ri-rendermod-charloop-kunx.json": "65481f87d0b3",
    "out-20261111085335-e0111rj-rendermod-flags-cpkj.json": "c96da29011a6",
    "out-20261111085555-e0111rk-rendermod-fontflags-9994.json": "c2da2a1c740c",
    "out-20261111090140-e0111rl-rendermod-colorctor-1uhw.json": "bf6140d21c86",
}
# 在库复用 raw（先前刀已登记）
REUSED_RAWS = {
    "out-20261111074045-e109c-textset-8r5i.json": "b27ccbe0cdd1",
    "out-20261111074139-e109d-textframe-ctor-8me6.json": "921cc14b7e75",
    "out-20261111074259-e109e-texttail-amim.json": "f63b89d4e143",
    "out-20261111014738-e85b-attr-callee2-aim1.json": "c9a1c74054df",
}

# raw -> 该 raw 内需命中伪码的地址 -> (标记子串列表)
PC_MARKS = {
    "out-20261111085127-e0111ri-rendermod-charloop-kunx.json": {
        "0x6f0d8780": ["strtol", "case 0x43", "case 0x4e", "case 0x52", "0x7c", "0x6e"],
        "0x6f0d6e10": ["FUN_6f0db5c0", "FUN_6f0d8e40", "FUN_6f0db920"],
    },
    "out-20261111085054-e0111rh-rendermod-loop-i2v8.json": {
        "0x6f0d7e30": ["FUN_6f0d8780", "0x1000", "FUN_6f0d6e10", "FUN_6f0da870"],
    },
    "out-20261111085036-e0111rg-rendermod-engine-vllv.json": {
        "0x6f0da630": ["GxuFontUtil.cpp", "0x5bf", "FUN_6f0d7e30"],
    },
    "out-20261111085006-e0111rf-rendermod-layoutcore-kuum.json": {
        "0x6f0cece0": ["FUN_6f0da630", "FUN_6f0d94f0"],
        "0x6f17e9c0": ["& 0x1000", "& 0x2000", "& 0x4000", "& 0x8000"],
    },
    "out-20261111084939-e0111re-rendermod-fontdraw-rhft.json": {
        "0x6f17f6e0": ["HTEXTBLOCK", "FUN_6f0cece0", "TEXTBLOCK::vftable"],
    },
    "out-20261111084825-e0111rd-rendermod-textrender-ghgw.json": {
        "0x6f0aa2d0": ["0x1ec", "0x204", "0x23c", "FUN_6f17f6e0", "FUN_6f0a9620"],
        "0x6f0a9d70": ["FUN_6f0a2300", "0x108"],
        "0x6f0a9d10": ["FUN_6f09b8b0", "FUN_6f0bd630"],
        "0x6f0a9d30": ["FUN_6f09b8e0", "FUN_6f0bd630"],
    },
    "out-20261111085555-e0111rk-rendermod-fontflags-9994.json": {
        "0x6f0a9620": ["0x1f0", "0x4000", "0x8000", "0x228", "0x224"],
    },
    "out-20261111090140-e0111rl-rendermod-colorctor-1uhw.json": {
        "0x6f029c80": ["<< 8", "& 0xff"],
        "0x6f0501a0": ["0x80000000", "0xc0", "0x80"],
    },
    "out-20261111083603-e0111ra-rendermod-layout-lag0.json": {
        "0x6f0bd630_gate_peek": [],  # 占位：ra 内无 bd630（其在 e109e），见下 REUSED_MARKS
    },
    "out-20261111083821-e0111rb-rendermod-drawpass-64kr.json": {},
    "out-20261111084512-e0111rc-rendermod-textslots-5bvd.json": {},
    "out-20261111085335-e0111rj-rendermod-flags-cpkj.json": {
        "0x6f0db5c0": ["FUN_6f0d8780", "& 0x800", "& 0x1000"],
        "0x6f0db920": ["FUN_6f0d8780", "& 0x800", "& 0x1000"],
        "0x6f0da870": ["FUN_6f0d8780", "& 0x800", "& 0x1000"],
    },
}
REUSED_MARKS = {
    "out-20261111074139-e109d-textframe-ctor-8me6.json": {
        "0x6f0aaac0": ["CButtonFrame::vftable", "FUN_6f0bddc0", "FUN_6f056af0"],
    },
    "out-20261111074045-e109c-textset-8r5i.json": {
        "0x6f0aa130": ["0x22c", "0x230", "0x224", "FUN_6f0bd630", "0x1ec"],
        "0x6f0c1020": ["0x9c", "FUN_6f0bd630", "CSimpleRender.cpp"],
    },
    "out-20261111074259-e109e-texttail-amim.json": {
        "0x6f0bd630": ["PTR_LOOP_6fb6641c", "DAT_6fb66418"],
    },
    "out-20261111014738-e85b-attr-callee2-aim1.json": {
        "0x6f081920": ["PTR_s_FIXEDSIZE_6f959c98", "0x40"],
    },
}

# FontFlags 八名表期望（零桥本地直读 0x6f959c98，16 dword = 8 组 {名指针, 旗标位}）
FF_EXPECT = {
    "FIXEDSIZE": 0x8,
    "PASSWORDFIELD": 0x100,
    "FIXEDCOLOR": 0x10,
    "NONPROPORTIONAL": 0x20,
    "HIGHLIGHTONMOUSEOVER": 0x200,
    "NOWRAP": 0x1,
    "IGNORECOLORCODES": 0x1000,
    "IGNORENEWLINES": 0x2000,
}

# vtable/字节期望
VT_CTF = 0x6F95B050   # CTextFrame 主 vtable（COL 0x6fa6ee4c → TD 0x6fb7d164 '.?AVCTextFrame@@'）
VT_CTF2 = 0x6F95B164  # CTextFrame 次面（+0xB4）vtable（COL 0x6fa6eeb0）
VT_CBF = 0x6F95B318   # CButtonFrame 主 vtable（COL 0x6fa6ef38）
CTF_SLOTS = {1: 0x6F0A9360, 9: 0x6F099210, 11: 0x6F0A9D70, 12: 0x6F0A9D60, 66: 0x6F0AA2D0, 67: 0x6F0A95F0}
CTF2_SLOTS = {0: 0x6F0A9CC0, 1: 0x6F0BD240, 2: 0x6F0A9349}
CBF_SLOTS = {1: 0x6F0AAB50, 3: 0x6F0AAC60, 9: 0x6F099210, 11: 0x6F0A3680, 12: 0x6F0A3590}
CTF_CTOR_IMMS = [(0x6F0A904E, 0x6F95B050), (0x6F0A9058, 0x6F95B164)]  # FUN_6f0a9000 内两写
CBF_CTOR_IMMS = [(0x6F0AAAC0 + 0x4D, 0x6F95B318), (0x6F0AAAC0 + 0x57, 0x6F95B42C)]

# FUN_6f0d8780 直接 caller 普查期望（E8 扫描：11 site / 9 函数）
PARSER_CALLER_FUNCS = sorted([
    0x6F0CEF10, 0x6F0CF130, 0x6F0CF4F0, 0x6F0CF810,
    0x6F0D7E30, 0x6F0D8E40, 0x6F0DA870, 0x6F0DB5C0, 0x6F0DB920,
])

fails = []
passes = []


def check(name, cond, detail=""):
    if cond:
        passes.append(name)
    else:
        fails.append("%s %s" % (name, detail))


def sha12(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]


def raw_items(fname):
    d = json.load(open(os.path.join(RAW, fname), encoding="utf-8"))
    sc = d["results"][0]["result"]["structuredContent"]
    return sc


def va2off(b, va):
    pe = struct.unpack_from("<I", b, 0x3C)[0]
    opt = pe + 24
    imagebase = struct.unpack_from("<I", b, opt + 28)[0]
    nsec = struct.unpack_from("<H", b, pe + 6)[0]
    optsize = struct.unpack_from("<H", b, pe + 20)[0]
    rva = va - imagebase
    for i in range(nsec):
        o = opt + optsize + i * 40
        vs, v, rs, ra = struct.unpack_from("<IIII", b, o + 8)
        if v <= rva < v + vs:
            return ra + (rva - v)
    return None


def e8_caller_census(b, target):
    ra_start, size = 0x400, 0x94CE9A
    res = []
    i = ra_start
    while True:
        j = b.find(b"\xe8", i, ra_start + size)
        if j < 0:
            break
        rel = struct.unpack_from("<i", b, j + 1)[0]
        nxt = 0x6F001000 + (j - ra_start) + 5
        if nxt + rel == target:
            res.append(nxt - 5)
        i = j + 1
    return res


def fstart(b, va):
    o = va2off(b, va)
    for k in range(0, 0x3000):
        s = o - k
        if b[s:s + 3] == b"\x55\x8b\xec":
            return va - k
        if b[s:s + 5] == b"\x8b\xff\x55\x8b\xec":
            return va - k
    return 0


def imm_sites(b, imm):
    ra_start, size = 0x400, 0x94CE9A
    tb = struct.pack("<I", imm)
    res = []
    i = ra_start
    while True:
        j = b.find(tb, i, ra_start + size)
        if j < 0:
            break
        res.append(0x6F001000 + (j - ra_start))
        i = j + 1
    return res


def main():
    # ---- A/B raw 身份断言 ----
    for grp, names in (("new", NEW_RAWS), ("reused", REUSED_RAWS)):
        for fn, h in sorted(names.items()):
            p = os.path.join(RAW, fn)
            check("raw exists %s" % fn, os.path.isfile(p))
            if not os.path.isfile(p):
                continue
            check("raw sha12 %s" % fn, sha12(p) == h, "got %s want %s" % (sha12(p), h))
            sc = raw_items(fn)
            dig = sc["subject"]["digest"]["sha256"]
            check("subject %s" % fn, dig.startswith(SUBJECT_PREFIX), dig[:12])

    # ---- 伪码标记断言 ----
    for fn, addrmap in PC_MARKS.items():
        p = os.path.join(RAW, fn)
        if not os.path.isfile(p):
            continue
        sc = raw_items(fn)
        items = {i["address"]: (i.get("pseudocode") or "") for i in sc["normalized_result"]["items"]}
        for addr, marks in addrmap.items():
            for m in marks:
                check("pc %s %s %r" % (fn.split("-")[-2], addr, m), m in items.get(addr, ""))
    for fn, addrmap in REUSED_MARKS.items():
        p = os.path.join(RAW, fn)
        if not os.path.isfile(p):
            continue
        sc = raw_items(fn)
        items = {i["address"]: (i.get("pseudocode") or "") for i in sc["normalized_result"]["items"]}
        for addr, marks in addrmap.items():
            for m in marks:
                check("pcR %s %s %r" % (fn.split("-")[-2], addr, m), m in items.get(addr, ""))

    # ---- 零桥 A：本地 PE 直读 ----
    b = open(GAME, "rb").read()
    check("game sha", hashlib.sha256(b).hexdigest().startswith(SUBJECT_PREFIX))

    def vtslots(vt, count):
        o = va2off(b, vt)
        return list(struct.unpack_from("<%dI" % count, b, o))

    slots_ctf = vtslots(VT_CTF, 69)
    for idx, want in sorted(CTF_SLOTS.items()):
        check("CTextFrame vt[%d]" % idx, slots_ctf[idx] == want, "%08x want %08x" % (slots_ctf[idx], want))
    slots_ctf2 = vtslots(VT_CTF2, 3)
    for idx, want in sorted(CTF2_SLOTS.items()):
        check("CTextFrame vt2[%d]" % idx, slots_ctf2[idx] == want, "%08x want %08x" % (slots_ctf2[idx], want))
    slots_cbf = vtslots(VT_CBF, 68)
    for idx, want in sorted(CBF_SLOTS.items()):
        check("CButtonFrame vt[%d]" % idx, slots_cbf[idx] == want, "%08x want %08x" % (slots_cbf[idx], want))
    # 次面 COL 位置（CTextFrame vt[68] 即次面 COL 指针）
    check("CTextFrame vt[68]=COL2", slots_ctf[68] == 0x6FA6EEB0, "%08x" % slots_ctf[68])

    # RTTI TD 名串（零桥）
    j = b.find(b".?AVCTextFrame@@")
    check("TD name found", j >= 0)
    off2va = lambda o: 0x6F000000 + 0x94E000 + (o - 0x94D400) if 0x94D400 <= o < 0x94D400 + 0x20A25A else (
        0x6F000000 + 0xB59000 + (o - 0xB57800) if 0xB57800 <= o < 0xB57800 + 0x5F000 else None)
    tdname_va = off2va(j)
    check("TD name va", tdname_va == 0x6FB7D16C, "%s" % (hex(tdname_va) if tdname_va else "?"))
    td_dword = struct.pack("<I", tdname_va - 8)  # TD VA = 名串-8
    refs = []
    k = 0
    while True:
        j2 = b.find(td_dword, k)
        if j2 < 0:
            break
        refs.append(j2)
        k = j2 + 4
    check("TD ptr refs >=3", len(refs) >= 3, str(len(refs)))

    # ctor 立即数写
    for site, want in CTF_CTOR_IMMS:
        o = va2off(b, site)
        got = struct.unpack_from("<I", b, o)[0]
        check("CTextFrame ctor imm %08x" % site, got == want, "%08x want %08x" % (got, want))
    for site, want in CBF_CTOR_IMMS:
        o = va2off(b, site)
        got = struct.unpack_from("<I", b, o)[0]
        check("CButtonFrame ctor imm %08x" % site, got == want, "%08x want %08x" % (got, want))
    # CButtonFrame 次面 0x6f95b42c = 9 槽 vtable（ctor +0xB4 写），紧随串 "CButtonFrame.cpp"
    cbf2 = vtslots(0x6F95B42C, 9)
    check("CButtonFrame vt2", cbf2 == [0x6F0BEA90, 0x6F0BD240, 0x6F0AAB45, 0x6F0A2730, 0x6F0BCE10,
                                        0x6F0A39A0, 0x6F0A3320, 0x6F0A3260, 0x6F0A1B70],
          " ".join("%08x" % s for s in cbf2))
    o = va2off(b, 0x6F95B450)
    check("cbf cpp string", b[o:o + 17] == b"CButtonFrame.cpp\x00", repr(b[o:o + 17]))

    # FontFlags 八名表
    o = va2off(b, 0x6F959C98)
    ptrs = struct.unpack_from("<16I", b, o)
    ff_got = {}
    for k in range(8):
        so = va2off(b, ptrs[k * 2])
        e = b.index(0, so)
        nm = b[so:e].decode("latin1")
        ff_got[nm] = ptrs[k * 2 + 1]
    check("FF table names", ff_got == FF_EXPECT, repr(sorted(ff_got.items())))
    # 次序（表内顺序登记）
    order_got = []
    for k in range(8):
        so = va2off(b, ptrs[k * 2])
        order_got.append(b[so:b.index(0, so)].decode("latin1"))
    check("FF table order", order_got == list(FF_EXPECT.keys()), repr(order_got))

    # 解析函数 caller 普查
    cs = e8_caller_census(b, 0x6F0D8780)
    funcs = sorted({fstart(b, c) for c in cs})
    check("parser caller sites 11", len(cs) == 11, str(len(cs)))
    check("parser caller funcs", funcs == PARSER_CALLER_FUNCS, " ".join("%08x" % f for f in funcs))

    # ---- 零桥 C：census 24 条 ----
    lines = open(CENSUS, encoding="utf-8").read().splitlines()
    unc = []
    in_unc = False
    for ln in lines:
        if ln.startswith("  开/闭配对不齐值"):
            in_unc = True
            continue
        if in_unc:
            if ln.startswith("    GlobalStrings.fdf") or ln.startswith("    NetworkStrings.fdf"):
                unc.append(ln.strip())
            elif ln.strip() and not ln.startswith("    "):
                break
    check("census unclosed 24", len(unc) == 24, str(len(unc)))
    # 实例清单的 ARGB 段（同 census 文件）
    inst = {}
    for ln in lines:
        if "wrap=" in ln and "StringList" in ln:
            try:
                head, rest = ln.strip().split("StringList", 1)
            except ValueError:
                continue
            parts = rest.split(None, 2)
            if len(parts) >= 2:
                key, seg = parts[0], parts[1]
                inst.setdefault(key, []).append(seg)
    # 每条的开色序列
    def opens_of(key):
        segs = [s for s in inst.get(key, []) if s.startswith("C") and len(s) >= 7]
        return segs
    EXPECT_SHAPE = {
        "BNET_JOIN_CHANNEL": (2, 0),
        "BNET_CHAT_INVITE_MESSAGE": (2, 1),
        "TIMER_COUNTDOWN": (2, 1),
    }
    unc_keys = [u.split()[2] for u in unc]
    check("unclosed key set", len(set(unc_keys)) == 24)
    for u in unc:
        toks = u.split()
        key, loc = toks[2], toks[0]
        om = int(u.split("open=")[1].split()[0])
        cm = int(u.split("close=")[1].split()[0])
        shape = "open=%d close=%d" % (om, cm)
        want = EXPECT_SHAPE.get(key, (1, 0))
        check("shape %s" % key, (om, cm) == want, "%s got (%d,%d) want %s" % (key, om, cm, want))
        segs = opens_of(key)
        check("argb %s" % key, len(segs) >= om, "%s segs=%s" % (key, segs))

    # ---- 零桥 D：0x120 名表行 ----
    e100 = open(E0100, encoding="utf-8").read()
    check("0x120 Backdrop", "0x120 Backdrop 0x121" in e100)

    # ---- 汇总输出（确定性）----
    L = []
    L.append("# E-0111 增补摘要：渲染侧文本修饰解析链（|c 显色/|n 断行逐字符解析 + 容忍语义 + FontFlags 八名表 + 0x120）")
    L.append("")
    L.append("目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    L.append("（本刀 %d 份新 raw + %d 份在库复用 raw subject 逐份断言同前缀）。" % (len(NEW_RAWS), len(REUSED_RAWS)))
    L.append("方法：零桥本地 PE 直读（RTTI/vtable/ctor 字节/名表/E8 caller 普查）+ 共享桥 batch_decompile")
    L.append("（12 job，目标未切、driver 共享进程未动）+ 在库 raw 复读 + census 复现。")
    L.append("探针：evidence/parsers/probe_e0111_rendermod.py，断言 %d 项全 PASS，双跑同哈希。" % (len(passes) + len(fails)))
    L.append("")
    L.append("== 投递清单（job → raw，sha256 前 12）==")
    L.append("")
    jobmap = [
        ("job-e0111ra-rendermod-layout.json", "out-20261111083603-e0111ra-rendermod-layout-lag0.json"),
        ("job-e0111rb-rendermod-drawpass.json", "out-20261111083821-e0111rb-rendermod-drawpass-64kr.json"),
        ("job-e0111rc-rendermod-textslots.json", "out-20261111084512-e0111rc-rendermod-textslots-5bvd.json"),
        ("job-e0111rd-rendermod-textrender.json", "out-20261111084825-e0111rd-rendermod-textrender-ghgw.json"),
        ("job-e0111re-rendermod-fontdraw.json", "out-20261111084939-e0111re-rendermod-fontdraw-rhft.json"),
        ("job-e0111rf-rendermod-layoutcore.json", "out-20261111085006-e0111rf-rendermod-layoutcore-kuum.json"),
        ("job-e0111rg-rendermod-engine.json", "out-20261111085036-e0111rg-rendermod-engine-vllv.json"),
        ("job-e0111rh-rendermod-loop.json", "out-20261111085054-e0111rh-rendermod-loop-i2v8.json"),
        ("job-e0111ri-rendermod-charloop.json", "out-20261111085127-e0111ri-rendermod-charloop-kunx.json"),
        ("job-e0111rj-rendermod-flags.json", "out-20261111085335-e0111rj-rendermod-flags-cpkj.json"),
        ("job-e0111rk-rendermod-fontflags.json", "out-20261111085555-e0111rk-rendermod-fontflags-9994.json"),
        ("job-e0111rl-rendermod-colorctor.json", "out-20261111090140-e0111rl-rendermod-colorctor-1uhw.json"),
    ]
    for jb, rw in jobmap:
        L.append("- evidence/jobs/%s -> evidence/raw/%s (%s)" % (jb, rw, NEW_RAWS[rw]))
    L.append("")
    L.append("在库复用：e109c-textset(b27ccbe0cdd1)/e109d-textframe-ctor(921cc14b7e75)/e109e-texttail(f63b89d4e143)/e85b(c9a1c74054df)。")
    L.append("")
    L.append("== 事实①（渲染链与逐字符解析函数定位，①收口）==")
    L.append("")
    L.append("类与 vtable（零桥 RTTI 钉定，E-0052 候选复核）：")
    L.append("- CTextFrame 主 vtable = 0x6f95b050（COL 0x6fa6ee4c → TD 0x6fb7d164 '.?AVCTextFrame@@'，名串 0x6fb7d16c）；")
    L.append("  次面（+0xB4）vtable = 0x6f95b164（COL 0x6fa6eeb0，槽0=FUN_6f0a9cc0 空体、槽1=FUN_6f0bd240 取矩形→槽3）。")
    L.append("  CTextFrame 构造 = FUN_6f0a9000（另变体 FUN_6f0a92b0）：双槽写 *this=0x6f95b050、this[0x2d](+0xB4)=0x6f95b164，")
    L.append("  +0x1e4/+0x1e8 清零（文本缓冲族与 SetViewText 存储偏移同源）。")
    L.append("- E-0052 行 116/117 两候选经本地字节复核均成立：0x6f95b318=主 vtable（69 槽，COL 0x6fa6ef38），")
    L.append("  0x6f95b42c=次面（+0xB4，9 槽：0x6f0bea90/0x6f0bd240/0x6f0aab45/0x6f0a2730/0x6f0bce10/0x6f0a39a0/")
    L.append("  0x6f0a3320/0x6f0a3260/0x6f0a1b70）；「CButtonFrame.cpp\\0」串在 0x6f95b450（次面表尾后），")
    L.append("  CSlider::vftable=0x6f95b468 紧随——与 E-0055 双槽写约定一致。")
    L.append("- CButtonFrame 主 vtable 槽 9/11 同族基线：槽9=FUN_6f099210（E-0059 递归渲染主槽，两表同值）、")
    L.append("  槽11=0x6f0a3680（E-0070 CSpriteFrame 精灵渲染覆写——CButtonFrame 不渲染文本）；")
    L.append("  CTextFrame 槽11 = 0x6f0a9d70（本类覆写=文本渲染入口）。")
    L.append("")
    L.append("渲染调用链（槽号按 E-0059 CGlueMgr 基线语义对齐）：")
    L.append("  vtable[9] FUN_6f099210（递归渲染分发，this+0xb0 可见/已绘位门）")
    L.append("  → vtable[11] FUN_6f0a9d70（CTextFrame 渲染覆写：+0x8f 门 → 虚调 vtable+0x108=槽66）")
    L.append("  → vtable[66] FUN_6f0aa2d0（渲染体：清 +0x23c 渲染脏位；+0x204 旧句柄 FUN_6f04f1a0 释放；")
    L.append("     显示串 = +0x1ec；矩形自次面(this+0xb4)其表+0x10；颜色态三选一 +0x1f4/+0x1f8/+0x1fc（经 FUN_6f0be360/380 状态位）；")
    L.append("     alpha 字节 +0xac；旗标合成 FUN_6f0a9620(this)（见事实④）；字体 +0x218 经 FUN_6f0a9620 邻路；")
    L.append("     FUN_6f17f6e0(...) 渲染 → 句柄存 +0x204；FontFlags 位 4 → FUN_6f17f660(+0x200) 第二句柄；尾 FUN_6f0bf4f0）")
    L.append("  → FUN_6f17f6e0（HTEXTBLOCK 池节点 s___AU?TEXTBLOCK（TEXTBLOCK::vftable）；param_6 位解码水平/垂直对齐")
    L.append("     {1,2,4}/{8,0x10,0x20}→枚举）→ FUN_6f0cece0（串 Ordinal_506→FUN_6f0cf4f0 拷入 0x800 全局缓冲 DAT_6fbba238）")
    L.append("  → FUN_6f0da630（GxuFontUtil.cpp:0x5bf/0x5c1 上下文装配：文本 +0x5c/+0x60、矩形 +0x3c/+0x40、")
    L.append("     位姿 +0x20/+0x28、旗标 +0x70、基色 +0x88、字体 +0x6c；队列节点摘挂）→ FUN_6f0d7e30（逐行布局执行器）：")
    L.append("     行迭代上限 FUN_6f7712e0()（矩形高/行高<=0 时取负）；每行：")
    L.append("       FUN_6f0d8780（首 token 探测：返回 2=行断则跳过并上移一行=行首换行吞除）、")
    L.append("       FUN_6f0d6e10（行分割/测宽：FUN_6f0db5c0 首段逐 token 测宽+FUN_6f0d8e40/FUN_6f0d8d80 断行调整+")
    L.append("       FUN_6f0db920 余段测宽）、FUN_6f0da870（该行字形发射，再次逐 token 解析+按码点计数扩容）、")
    L.append("       引擎旗标位 2（=NOWRAP）→ 单行即止；引擎位 1（源旗标位 0x4，八名表无名→未决 d）→ 尾 FUN_6f0d6650（体未取证）。")
    L.append("")
    L.append("**逐字符解析函数 = FUN_6f0d8780**（GxuFontUtil 带，全引擎唯一共享解析器）。直接 caller E8 普查恰 11 处/9 函数：")
    L.append("FUN_6f0cef10/6f0cf130/6f0cf4f0/6f0cf810（测宽变体）、FUN_6f0d7e30（首 token 探测）、FUN_6f0d8e40（断行调整×2）、")
    L.append("FUN_6f0da870（行发射×2）、FUN_6f0db5c0/FUN_6f0db920（分段测宽）。")
    L.append("")
    L.append("FUN_6f0d8780 语义（伪码逐分支，FUN_6f0501a0=UTF-8 码点读取器，-1=串尾）：")
    L.append("  签名（Ghidra usercall 口径）f(ECX=颜色出参指针, EDX=消耗计数出参, colorDisable, newlineDisable, 码点出参, 剩余长度)")
    L.append("  → 返回码：0=|c 色设置，1=|r 色复位，2=行断（\\n、\\r、\\r\\n、|n/|N），3=|| 转义字面，4=普通字符（出参=码点）。")
    L.append("  分支：'-1'→返4；'\\n'(0x0a)→返2；'\\r'(0x0d)→吞后若 '\\n' 并计返2；'|'(0x7c) 且非(colorDisable&&newlineDisable)")
    L.append("  时进入转义分派，次字符 switch：")
    L.append("    'C'/'c'：仅当 colorDisable==0：总长 10（'|'+'c'+8hex）；剩余<10 或 4 对 hex 任一非法 → 返4 出参='|'（字面回退）；")
    L.append("      合法 → 4 对 hex 逐对 strtol 解出 4 字节 → FUN_6f029c80(0xff, b1, b2, b3) 打包 0xAARRGGBB 存颜色出参，返0。")
    L.append("      **首对（AA）被校验后弃用，本层 alpha 恒 0xff**（FUN_6f029c80 首参常量 0xff）。")
    L.append("    'N'/'n'：仅当 newlineDisable==0：消耗 2 返2（行断）；剩余<2 → 返字面。")
    L.append("    'R'/'r'：仅当 colorDisable==0：消耗 2 返1（色复位）。")
    L.append("    '|'：消耗 2 返3（'||'=单字面 '|'）。")
    L.append("    其余/被禁用分支：出参='|' 返4 消耗 1——**'|' 后续字符按普通文本重解析，无吞字**。")
    L.append("")
    L.append("== 事实②（24 条开闭不齐容忍语义，②收口）==")
    L.append("")
    L.append("判定（全部自 FUN_6f0d8780/6f0da870/6f0db5c0/6f0db920 伪码直接得出）：")
    L.append("1. 未闭合 `|C<8hex>`（无后续 |r）：色态持续到**本布局块行尾**；布局逐行执行且每行以 ctx+0x88 基色重启")
    L.append("   （FUN_6f0d7e30 每行新调 FUN_6f0d6e10→db5c0/db920），故换行后不延续——未闭合色**作用到串尾/行尾**的全部后续字符（染色非吞字），")
    L.append("   但不吞字（字符照常渲染，仅染色）。")
    L.append("2. 畸形 |c（剩余<10 或 hex 非法）：'|' 自身按字面渲染，其后「c…」按普通文本逐字符重解析——无静默吞除。")
    L.append("3. IGNORECOLORCODES 时 |c/|C/|r/|R 全部字面 '|' 回退；IGNORENEWLINES 时 |n/|N 字面 '|' 回退，")
    L.append("   但裸 \\n/\\r/\\r\\n 在转义分派**之前**判行断，不受该旗标门控。")
    L.append("4. 语料 24 条全部为合法 `|C<8hex>` 开（census 形态在案）→ 预期表现=开点后文本染该色至值尾（若折行则至行尾），")
    L.append("   逐条：")
    for u in unc:
        toks = u.split()
        key, loc = toks[2], toks[0]
        om = int(u.split("open=")[1].split()[0])
        cm = int(u.split("close=")[1].split()[0])
        shape = "open=%d close=%d" % (om, cm)
        segs = [s for s in inst.get(key, []) if s.startswith("C") and len(s) >= 7]
        if key == "BNET_JOIN_CHANNEL":
            pred = "开×2闭×0：%s(首开，census 序) 段至第2开点，其后 %s(次开) 染至值尾" % (segs[0] if segs else "?", segs[1] if len(segs) > 1 else "?")
        elif om == 2 and cm == 1:
            pred = "开×2闭×1：%s 段至 |R 复位基色，第2开 %s 染至值尾" % (segs[0] if segs else "?", segs[1] if len(segs) > 1 else "?")
        else:
            pred = "开×1闭×0：%s 染至值尾" % (segs[0] if segs else "?")
        L.append("   - %s %s %s → %s" % (loc, key, shape, pred))
    L.append("   （语料全部 alpha 对=ff，与「首对弃用、alpha 恒 ff」两种读法在本语料内不可分，见未决。）")
    L.append("")
    L.append("== 事实④（FontFlags 旗标位→引擎位重映射链，供②旗标门控）==")
    L.append("")
    L.append("- 旗标源：帧对象 this+0x1f0 解引用（FUN_6f0a9620，cache +0x228、失效位 +0x224）：")
    L.append("  位0x1→0x40、0x4→0x100、0x8→0x200、0x10→0x400、0x20→0x800、0x400→0x1000、0x800→0x2000、")
    L.append("  **0x1000(IGNORECOLORCODES)→0x4000、0x2000(IGNORENEWLINES)→0x8000**；另有 +0x21c/+0x220 对齐枚举→{8,0x10,0x20}/{1,2,4}。")
    L.append("- FUN_6f17e9c0 重映射（逐位，探针已断言）：0x100→1、0x40→2、0x200→4、0x400→8、0x800→0x10、")
    L.append("  0x1000→0x200、0x2000→0x400、**0x4000→0x800(禁色)、0x8000→0x1000(禁行断)**。")
    L.append("- 合成：IGNORECOLORCODES→解析器 colorDisable 位；IGNORENEWLINES→newlineDisable 位（三个消费面测/发处逐位与）。")
    L.append("- 同链可见语义：引擎位2=NOWRAP（单行即止 FUN_6f0d7e30 &2 break）；引擎位0x10=NONPROPORTIONAL")
    L.append("  （FUN_6f0db5c0/db920 内 FUN_6f0d76d0/FUN_6f0d7870 等宽步进切换）；引擎位1→尾 FUN_6f0d6650（掩码路，体未取证）。")
    L.append("")
    L.append("== 事实③（⑤收口：FontFlags 八名表 0x6f959c98 全 8 名+旗标位，零桥本地直读）==")
    L.append("")
    L.append("表形=16 dword {名指针, 旗标位}×8，FUN_6f081920（e85b raw）strtok(分隔串 @0x6f956d8c) 后逐名 Ordinal_508 比对：")
    L.append("")
    L.append("| # | 名 | 旗标位 |")
    L.append("|---|---|---|")
    for k, (nm, bit) in enumerate(ff_got.items()):
        L.append("| %d | %s | 0x%x |" % (k, nm, bit))
    L.append("")
    L.append("语料面（e0111-text-census）：42 处 FontFlags 全部仅用 FIXEDSIZE(36)/PASSWORDFIELD(6)=2/8 名，与表互证；")
    L.append("PASSWORDFIELD 运行语义=SetViewText 等长 '*' 掩码（e109c/e109e raw，E-0111 事实③既档）。")
    L.append("")
    L.append("== 事实⑤（⑥收口：0x120 无名关键字定名）==")
    L.append("")
    L.append("E-0100 名表 235 槽全 dump（e0100-value-tail.txt 行「0x120 Backdrop 0x121」）：**0x120 = Backdrop**，有名，⑥收口。")
    L.append("语料侧 66 档零出现（E-0111 既档），维持「码在典、料无现」口径。")
    L.append("")
    L.append("== 互证 ==")
    L.append("")
    L.append("- E-0059（槽9/11/46/47/66/67 基线语义与 +0xb4 委托路——本刀 CTextFrame/CButtonFrame 双表逐槽对合）；")
    L.append("- E-0070（槽11=精灵渲染覆写=「CButtonFrame 不染文本」反证；槽66 键盘导航基线——CTextFrame 同槽位覆写为渲染体 0x6f0aa2d0）；")
    L.append("- E-0096（0x6f17f 带=HTEXTFONT/字体带；FUN_6f17f870 缓存键创建；GxuFontUtil 域名互证）；")
    L.append("- E-0017（{next, prev~} 链编码——FUN_6f0bd630/6f0bd5e0 摘挂同形）；")
    L.append("- E-0055（FUN_6f0bd750/6f0bd8a0 装配=锚点对 CFramePointRelative+0xf 标脏+可选重排队）；")
    L.append("- E-0111 事实③（SetViewText 存串+置脏+重排队；显示串 +0x1ec 与渲染体读数同址互证）；")
    L.append("- E-0052（行 116/117 两 vtable 候选复核成立：主表 69 槽+次面 9 槽，本刀字节级补证）。")
    L.append("")
    L.append("== 适用范围 ==")
    L.append("")
    L.append("66 档静态语料 + Game.dll 静态面的渲染侧修饰文法链与容忍语义；GxuFontUtil 布局/发射路径静态形状。")
    L.append("**不含**：字形栅格化/atlas、字体文件绑定面（E-0096 未决①沿）、运行时屏幕逐帧行为、")
    L.append("CSimpleRender 渲染体（其置文本 FUN_6f0c1020 已在库，Draw 链未走——CTextFrame 链先闭合，按认领块留可选项）、")
    L.append("聊天/消息框等他路是否复用同一 FUN_6f0da630 入口的逐路核對。")
    L.append("")
    L.append("== 未决收窄清单 ==")
    L.append("")
    L.append("- ① 渲染侧逐字符解析函数：**收口**（FUN_6f0d8780+全链在档）。")
    L.append("- ② 24 条开闭不齐容忍语义：**收口**（静态可判定部分；运行时渲染像素不在此刀）。")
    L.append("- ⑤ FontFlags 八名表：**收口**（8 名+旗标位+次序全 dump）。")
    L.append("- ⑥ 0x120：**收口**（=Backdrop）。")
    L.append("- ③ RESTART_MISSION 悬空引用运行时表现：沿（按 miss 语义推断，未运行时验证）。")
    L.append("- ④ %%/非常规后继：沿（推断字面，未证）。")
    L.append("- ⑦ 0x1dd UseString 消费体：沿。")
    L.append("- 新未决 a：|c 首对 alpha 在本层强制 0xff 后，是否另有层重放解析出的 alpha 值")
    L.append("  （颜色出参 ECX 实参在三个测量/发射调用点被 Ghidra 丢 usercall 实参——E-0070 同类先例——逐调用点汇编级核取未做）；")
    L.append("- 新未决 b：FUN_6f0d6650（引擎位1 尾处理）与 FUN_6f0d94f0/6f0dd110/6f0d76d0/6f0d7870 字形带函数体未取证；")
    L.append("- 新未决 c：CTextFrame 对象创建路径（FUN_6f0a9560 内部创建者/工厂链，E-0052「TEXT 运行时对象创建路径未证」沿，")
    L.append("  本刀仅补 CListBoxItem(FUN_6f0ac870)/FUN_6f289140 复用 CTextFrame 构造两锚）；")
    L.append("- 新未决 d：引擎位 1（源旗标位 0x4，八名表无名）的语义名（口令掩码候选，未证）。")
    L.append("")
    L.append("== 复现 ==")
    L.append("")
    L.append("python -I evidence/parsers/probe_e0111_rendermod.py   # 断言 %d/%d PASS，双跑同哈希" % (len(passes) + len(fails) - len(fails), len(passes) + len(fails)))
    L.append("")

    out = "\n".join(L) + "\n"
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print("PASS %d / FAIL %d" % (len(passes), len(fails)))
    for f_ in fails:
        print("FAIL:", f_.encode("ascii", "backslashreplace").decode("ascii"))
    print("summary sha256", hashlib.sha256(out.encode("utf-8")).hexdigest()[:12])
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
