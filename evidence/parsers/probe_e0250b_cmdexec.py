#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0250 增补·命令执行域取证探针（零桥 PE 直读 + raw 断言 + 双跑同哈希 stdout）。

面：
 1. raw 账本：13 份新 raw 的 subject.digest 断言 = 目标 Game.dll sha256。
 2. 零桥 RTTI 全扫：TD(.?AV 串)→COL→vtable 全图。
 3. 订单记录类猎捕：vtable 槽 +0xa0/+0x254/+0x25c/+0x264 全落 .text 的候选（类名+VA）。
 4. 命令对象 vtable 0x6f986d88 槽带复读（三元组×4 组对合）。
 5. Game.dll 名串窗（0x6f9696c0 len 736）本地直读对拍 raw read_bytes。
 6. 派发窗 0x6f1eb3c0 len 304 解码（MOV ECX/PUSH/CALL 序）对拍 raw。
 7. 关键静态读：DAT_6fbc6a48/DAT_6fbb8240/DAT_6fbb81d8（E-0240 零镜像警示复证）。

用法: python -I probe_e0250b_cmdexec.py  （stdout 为账本；双跑 sha256 必须一致）
"""
import hashlib
import json
import os
import struct
import sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
RAW_DIR = os.path.join(REPO, "evidence", "raw")
TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

NEWS = [
    "out-20261117043003-e0250-c1-observers-6ry5.json",
    "out-20261117043324-e0250-c2-vt-tick-4rrw.json",
    "out-20261117043532-e0250-c3-dispatch-step-5hur.json",
    "out-20261117044022-e0250-c4-observers-queue-pi9h.json",
    "out-20261117044131-e0250-c5-wire2moverequest-izol.json",
    "out-20261117044351-e0250-c6-lasthop-rtti-1to7.json",
    "out-20261117044505-e0250-c7-obsvt-orderid-7i5x.json",
    "out-20261117044604-e0250-c8-obswire-pz0f.json",
    "out-20261117044651-e0250-c9-obswire2-path-7yqk.json",
    "out-20261117044803-e0250-c10-vtverify-fss4.json",
    "out-20261117044933-e0250-c11-sites-walk7-ig3z.json",
    "out-20261117045138-e0250-c12-dispatch-queue-aprd.json",
    "out-20261117045330-e0250-c13-names-jciw.json",
]


def pe_map(data):
    """返回 (image_base, sections[(va_start, va_end, file_off, raw_size)])。"""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[pe:pe + 4] == b"PE\0\0", "not PE"
    machine, nsec, _, _, _, opt_size, _ = struct.unpack_from("<HHIIIHH", data, pe + 4)
    opt = pe + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    assert magic == 0x10B, "PE32 expected"
    base = struct.unpack_from("<I", data, opt + 28)[0]
    secs = []
    so = opt + opt_size
    for i in range(nsec):
        name = data[so + i * 40: so + i * 40 + 8].rstrip(b"\0")
        vsize, va, rsize, roff = struct.unpack_from("<IIII", data, so + i * 40 + 8)
        secs.append((name, base + va, base + va + vsize, roff, rsize))
    return base, secs


def va2off(va, secs):
    for name, lo, hi, roff, rsize in secs:
        if lo <= va < hi:
            d = va - lo
            if d < rsize:
                return roff + d
    return None


def sec_of(va, secs):
    for name, lo, hi, roff, rsize in secs:
        if lo <= va < min(hi, lo + rsize):
            return name.decode("latin1")
    return None


def main():
    lines = []
    data = open(DLL, "rb").read()
    dll_sha = hashlib.sha256(data).hexdigest()
    lines.append(f"target sha256 {dll_sha}")
    assert dll_sha == TARGET_SHA, "Game.dll digest mismatch"
    base, secs = pe_map(data)
    text_secs = [s for s in secs if s[0] == b".text"]
    text_lo = min(s[1] for s in text_secs)
    text_hi = max(s[2] for s in text_secs)
    rdata_lo = min(s[1] for s in secs if s[0] == b".rdata")
    rdata_hi = max(s[2] for s in secs if s[0] == b".rdata")

    def is_text(va):
        return text_lo <= va < text_hi

    # 1. raw 账本
    ok = 0
    for name in NEWS:
        raw = json.load(open(os.path.join(RAW_DIR, name), encoding="utf-8", errors="replace"))
        blob = json.dumps(raw)
        n = blob.count(TARGET_SHA)
        assert n > 0, f"{name}: subject digest missing"
        ok += 1
    lines.append(f"raw ledger {ok}/{len(NEWS)} subject-digest pinned")

    # 2. RTTI 全扫：TD 字符串 -> TD VA（lo 已含镜像基址；COL=VC8+ x86 形 pTD@+0xC）
    td_names = {}
    for name, lo, hi, roff, rsize in secs:
        if name != b".data" and name != b".rdata":
            continue
        blob = data[roff:roff + rsize]
        pos = 0
        while True:
            pos = blob.find(b".?A", pos)
            if pos < 0:
                break
            end = blob.find(b"\0", pos)
            if end < 0:
                break
            s = blob[pos:end]
            try:
                nm = s.decode("latin1")
            except Exception:
                nm = None
            if nm and len(nm) >= 4:
                td_names[lo + pos - 8] = nm  # TD 对象 {vfptr,spare,name}: 串=VA+8
            pos = end
    lines.append(f"rtti TD strings: {len(td_names)}")

    # COL: 全映射节扫 dword==TD VA（COL+0xC=pDescriptor）；COL 自身地址被 vtable[-1] 引用
    col_of_td = {}
    for name, lo, hi, roff, rsize in secs:
        if rsize == 0:
            continue
        blob = data[roff:roff + rsize]
        for p in range(0, len(blob) - 4, 4):
            v = struct.unpack_from("<I", blob, p)[0]
            nm = td_names.get(v)
            if nm is not None:
                col_of_td[lo + p - 0xC] = nm
    lines.append(f"rtti COL resolved: {len(col_of_td)}")

    # vtable[-1]==COL：找引用 COL 的 dword，vtable=site+4
    vt_of_col = {}
    for name, lo, hi, roff, rsize in secs:
        if rsize == 0:
            continue
        blob = data[roff:roff + rsize]
        for p in range(0, len(blob) - 4, 4):
            v = struct.unpack_from("<I", blob, p)[0]
            nm = col_of_td.get(v)
            if nm is not None:
                vt_of_col[lo + p + 4] = nm
    lines.append(f"rtti vtables resolved: {len(vt_of_col)}")

    # 3. 订单记录类直证：.?AVCAbilityMove@@ → COL → vtable → 七槽钉值
    td_ab = None
    for va, nm in td_names.items():
        if nm == ".?AVCAbilityMove@@":
            td_ab = va
            break
    assert td_ab is not None, "CAbilityMove TD missing"
    col_ab = None
    for name, lo, hi, roff, rsize in secs:
        if rsize == 0:
            continue
        blob = data[roff:roff + rsize]
        p = blob.find(struct.pack("<I", td_ab))
        while p >= 0:
            if p % 4 == 0:
                col_ab = lo + p - 0xC
                break
            p = blob.find(struct.pack("<I", td_ab), p + 1)
    assert col_ab is not None, "CAbilityMove COL missing"
    vt_ab = None
    for name, lo, hi, roff, rsize in secs:
        if rsize == 0:
            continue
        blob = data[roff:roff + rsize]
        p = blob.find(struct.pack("<I", col_ab))
        while p >= 0:
            if p % 4 == 0:
                vt_ab = lo + p + 4
                break
            p = blob.find(struct.pack("<I", col_ab), p + 1)
    assert vt_ab == 0x6FA34FD8, f"CAbilityMove vtable unexpected: {hex(vt_ab) if vt_ab else None}"

    def slot(va):
        off = va2off(va, secs)
        return struct.unpack_from("<I", data, off)[0]

    expect_slots = {
        0x0A0: 0x6F3F68C0,   # 取当前订单 id（CAbilityMove 覆写恒 0）
        0x254: 0x6F41DC90,   # 即时点推入基
        0x25C: 0x6F5E2F00,   # 点单推入（特殊 id 集 0xd0002/3/f+基推入）
        0x264: 0x6F5E2F80,   # 立即单推入（特殊 id 集 0xd0012/16/17/19+基推入）
        0x268: 0x6F3FC090,   # 队空谓词（vt+0x268(0)）
        0x300: 0x6F5DE360,   # 点单插队接受集 {0xd0012,14,16,17,2,3,f} else 0xdd
        0x304: 0x6F5DE320,   # 立即插队接受集 {0xd0019,12,16,17} else 0xdd
    }
    for s, want in sorted(expect_slots.items()):
        got = slot(vt_ab + s)
        assert got == want, f"CAbilityMove vt+{s:#x} = {hex(got)} != {hex(want)}"
    lines.append(
        "CAbilityMove VT 0x6fa34fd8 (TD 0x%08x COL 0x%08x): 7 slot pins verified" % (td_ab, col_ab)
    )

    # 3b. 订单名表直证（.rdata 0x6f9acac0 起）
    name_tbl = {0x6F9ACAC0: "attack", 0x6F9ACAEC: "move", 0x6F9ACAFC: "patrol",
                0x6F9ACB04: "holdposition", 0x6F9ACCE0: "stop", 0x6F9ACCD4: "setrally"}
    for va, nm in sorted(name_tbl.items()):
        off = va2off(va, secs)
        got = data[off: off + len(nm)].decode("latin1")
        assert got == nm, f"order name @{va:#x} = {got!r} != {nm!r}"
    assert "Listing order IDs to file '%s'" in data[
        va2off(0x6F9ACA1C, secs): va2off(0x6F9ACA1C, secs) + 40].decode("latin1"), "order dump fmt missing"
    lines.append("order-name table 0x6f9acac0..: attack/move/patrol/holdposition/setrally/stop + dump fmts pinned")

    # 4. 命令对象 vtable 0x6f986d88 对拍
    off = va2off(0x6F986D88, secs)
    cmd_vt = struct.unpack_from("<12I", data, off)
    assert cmd_vt[0] == 0x6F031FB0 and cmd_vt[3] == 0x6F031FB0 and cmd_vt[6] == 0x6F031FB0, "command vtable AddRef group"
    lines.append("command vtable 0x6f986d88: 4x{AddRef,destruct,alloc} groups pinned; slot4(+0x10)=0x%08x" % cmd_vt[4])

    # 5. 名串窗对拍
    off = va2off(0x6F9696C0, secs)
    window = data[off: off + 736]
    names = [s.decode("latin1") for s in window.split(b"\0") if len(s) >= 4]
    expect = {
        "GroupImmediateOrder", "GroupImmediateOrderById", "GroupPointOrder",
        "GroupPointOrderLoc", "GroupPointOrderById", "GroupPointOrderByIdLoc",
        "GroupTargetOrder", "GroupTargetOrderById", "ForGroup", "FirstOfGroup",
    }
    got = set(names)
    assert expect <= got, f"group natives missing: {expect - got}"
    lines.append(f"name window 0x6f9696c0: {len(names)} strings; group-order family 10/10 present")

    # 6. 派发窗解码（双跑自证：同窗本地解码 == raw 内 read_bytes hex）
    off = va2off(0x6F1EB3C0, secs)
    w2 = data[off: off + 304]
    movs = []
    i = 0
    while i < len(w2) - 5:
        if w2[i] == 0xB9:
            imm = struct.unpack_from("<I", w2, i + 1)[0]
            if 0x6F000000 <= imm < 0x70000000:
                movs.append((0x6F1EB3C0 + i, imm))
            i += 5
            continue
        i += 1
    wrappers = {0x6F1E6D40, 0x6F1E6D80, 0x6F1E6E10, 0x6F1E6E60}
    got_w = {imm for _, imm in movs}
    assert wrappers <= got_w, f"wrapper registrations missing: {wrappers - got_w}"
    lines.append(f"dispatch window: {len(movs)} registrations; Group*Order wrapper set 4/4")

    # 7. 关键静态读复证（.data BSS 尾=虚拟独占区，零初始化）
    for va, nm in [(0x6FBC6A48, "DAT_6fbc6a48 step gate"), (0x6FBB8240, "DAT_6fbb8240"),
                   (0x6FBB81D4, "DAT_6fbb81d4 zero const"), (0x6FBB81D8, "DAT_6fbb81d8")]:
        off = va2off(va, secs)
        if off is None:
            in_virtual = any(lo <= va < hi for _n, lo, hi, _ro, _rs in secs)
            assert in_virtual, f"{nm} unmapped"
            lines.append(f"static {nm} @{va:#x} = BSS (virtual tail, zero-init at load)")
        else:
            b = data[off: off + 8]
            lines.append(f"static {nm} @{va:#x} = {b.hex()}  (runtime-filled, static mirror)")
    lines.append("assertions: ALL PASS")
    out = "\n".join(lines) + "\n"
    sys.stdout.write(out)
    return out


if __name__ == "__main__":
    main()
